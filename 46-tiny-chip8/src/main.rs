#![no_std]
#![no_main]

use core::panic::PanicInfo;

const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    unsafe {
        write_all(1, b"\x1b[?25h\x1b[0m\r\n");
        libc::exit(1);
    }
}

unsafe fn write_all(fd: i32, mut buf: &[u8]) {
    while !buf.is_empty() {
        let ret = libc::write(fd, buf.as_ptr() as *const libc::c_void, buf.len());
        if ret <= 0 {
            libc::exit(1);
        }
        buf = &buf[ret as usize..];
    }
}

fn now_ms() -> i64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe {
        libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts);
    }
    ts.tv_sec as i64 * 1000 + ts.tv_nsec as i64 / 1_000_000
}

struct Emu {
    ram: [u8; 4096],
    v: [u8; 16],
    i: u16,
    pc: u16,
    stack: [u16; 16],
    sp: usize,
    display: [u8; 64 * 32],
    keys: [bool; 16],
    delay: u8,
    sound: u8,
    wait: Option<u8>,
    rng: u64,
}

impl Emu {
    fn new(seed: u64) -> Self {
        let mut ram = [0u8; 4096];
        ram[0x50..0x50 + FONT.len()].copy_from_slice(&FONT);
        Self {
            ram,
            v: [0; 16],
            i: 0,
            pc: 0x200,
            stack: [0; 16],
            sp: 0,
            display: [0; 64 * 32],
            keys: [false; 16],
            delay: 0,
            sound: 0,
            wait: None,
            rng: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    fn rand(&mut self) -> u8 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        (x >> 24) as u8
    }

    fn draw(&mut self, x: usize, y: usize, n: u8) {
        let x0 = (self.v[x] % 64) as usize;
        let y0 = (self.v[y] % 32) as usize;
        self.v[0xF] = 0;
        for row in 0..n as usize {
            let bits = self.ram[((self.i as usize) + row) & 0xFFF];
            let py = (y0 + row) % 32;
            for col in 0..8 {
                if bits & (0x80 >> col) != 0 {
                    let px = (x0 + col) % 64;
                    let idx = py * 64 + px;
                    if self.display[idx] != 0 {
                        self.v[0xF] = 1;
                    }
                    self.display[idx] ^= 1;
                }
            }
        }
    }

    fn step(&mut self) {
        let pc = (self.pc & 0xFFF) as usize;
        let op = ((self.ram[pc] as u16) << 8) | self.ram[(pc + 1) & 0xFFF] as u16;
        self.pc = self.pc.wrapping_add(2) & 0xFFF;

        let nnn = op & 0x0FFF;
        let nn = (op & 0x00FF) as u8;
        let n = (op & 0x000F) as u8;
        let x = ((op >> 8) & 0x000F) as usize;
        let y = ((op >> 4) & 0x000F) as usize;

        match op & 0xF000 {
            0x0000 => match op {
                0x00E0 => self.display = [0; 64 * 32],
                0x00EE => {
                    if self.sp > 0 {
                        self.sp -= 1;
                        self.pc = self.stack[self.sp] & 0xFFF;
                    }
                }
                _ => {}
            },
            0x1000 => self.pc = nnn,
            0x2000 => {
                if self.sp < self.stack.len() {
                    self.stack[self.sp] = self.pc;
                    self.sp += 1;
                }
                self.pc = nnn;
            }
            0x3000 => {
                if self.v[x] == nn {
                    self.pc = self.pc.wrapping_add(2) & 0xFFF;
                }
            }
            0x4000 => {
                if self.v[x] != nn {
                    self.pc = self.pc.wrapping_add(2) & 0xFFF;
                }
            }
            0x5000 => {
                if self.v[x] == self.v[y] {
                    self.pc = self.pc.wrapping_add(2) & 0xFFF;
                }
            }
            0x6000 => self.v[x] = nn,
            0x7000 => self.v[x] = self.v[x].wrapping_add(nn),
            0x8000 => match n {
                0x0 => self.v[x] = self.v[y],
                0x1 => self.v[x] |= self.v[y],
                0x2 => self.v[x] &= self.v[y],
                0x3 => self.v[x] ^= self.v[y],
                0x4 => {
                    let (res, carry) = self.v[x].overflowing_add(self.v[y]);
                    self.v[x] = res;
                    self.v[0xF] = carry as u8;
                }
                0x5 => {
                    let (res, borrow) = self.v[x].overflowing_sub(self.v[y]);
                    self.v[x] = res;
                    self.v[0xF] = (!borrow) as u8;
                }
                0x6 => {
                    let bit = self.v[x] & 1;
                    self.v[x] >>= 1;
                    self.v[0xF] = bit;
                }
                0x7 => {
                    let (res, borrow) = self.v[y].overflowing_sub(self.v[x]);
                    self.v[x] = res;
                    self.v[0xF] = (!borrow) as u8;
                }
                0xE => {
                    let bit = self.v[x] >> 7;
                    self.v[x] <<= 1;
                    self.v[0xF] = bit;
                }
                _ => {}
            },
            0x9000 => {
                if self.v[x] != self.v[y] {
                    self.pc = self.pc.wrapping_add(2) & 0xFFF;
                }
            }
            0xA000 => self.i = nnn,
            0xB000 => self.pc = (nnn + self.v[0] as u16) & 0xFFF,
            0xC000 => {
                let r = self.rand();
                self.v[x] = r & nn;
            }
            0xD000 => self.draw(x, y, n),
            0xE000 => match nn {
                0x9E => {
                    if self.keys[x] {
                        self.pc = self.pc.wrapping_add(2) & 0xFFF;
                    }
                }
                0xA1 => {
                    if !self.keys[x] {
                        self.pc = self.pc.wrapping_add(2) & 0xFFF;
                    }
                }
                _ => {}
            },
            0xF000 => match nn {
                0x07 => self.v[x] = self.delay,
                0x0A => self.wait = Some(x as u8),
                0x15 => self.delay = self.v[x],
                0x18 => self.sound = self.v[x],
                0x1E => self.i = self.i.wrapping_add(self.v[x] as u16) & 0xFFF,
                0x29 => self.i = 0x50 + (self.v[x] & 0x0F) as u16 * 5,
                0x33 => {
                    self.ram[self.i as usize & 0xFFF] = self.v[x] / 100;
                    self.ram[(self.i as usize + 1) & 0xFFF] = (self.v[x] / 10) % 10;
                    self.ram[(self.i as usize + 2) & 0xFFF] = self.v[x] % 10;
                }
                0x55 => {
                    for k in 0..=x {
                        self.ram[((self.i as usize) + k) & 0xFFF] = self.v[k];
                    }
                    self.i = self.i.wrapping_add(x as u16 + 1) & 0xFFF;
                }
                0x65 => {
                    for k in 0..=x {
                        self.v[k] = self.ram[((self.i as usize) + k) & 0xFFF];
                    }
                    self.i = self.i.wrapping_add(x as u16 + 1) & 0xFFF;
                }
                _ => {}
            },
            _ => {}
        }
    }
}

fn append(out: &mut [u8], len: &mut usize, bytes: &[u8]) {
    let end = *len + bytes.len();
    if end <= out.len() {
        out[*len..end].copy_from_slice(bytes);
        *len = end;
    }
}

fn render(emu: &Emu) {
    let mut out = [0u8; 4096];
    let mut len = 0usize;
    append(&mut out, &mut len, b"\x1b[H");
    let mut y = 0;
    while y < 32 {
        let mut x = 0;
        while x < 64 {
            let top = emu.display[y * 64 + x] != 0;
            let bot = emu.display[(y + 1) * 64 + x] != 0;
            let glyph: &[u8] = match (top, bot) {
                (true, true) => "█".as_bytes(),
                (true, false) => "▀".as_bytes(),
                (false, true) => "▄".as_bytes(),
                (false, false) => b" ",
            };
            append(&mut out, &mut len, glyph);
            x += 1;
        }
        append(&mut out, &mut len, b"\r\n");
        y += 2;
    }
    unsafe {
        write_all(1, &out[..len]);
    }
}

fn key_of(b: u8) -> Option<usize> {
    match b {
        b'1' => Some(1),
        b'2' => Some(2),
        b'3' => Some(3),
        b'4' => Some(0xC),
        b'q' | b'Q' => Some(4),
        b'w' | b'W' => Some(5),
        b'e' | b'E' => Some(6),
        b'r' | b'R' => Some(0xD),
        b'a' | b'A' => Some(7),
        b's' | b'S' => Some(8),
        b'd' | b'D' => Some(9),
        b'f' | b'F' => Some(0xE),
        b'z' | b'Z' => Some(0xA),
        b'x' | b'X' => Some(0),
        b'c' | b'C' => Some(0xB),
        b'v' | b'V' => Some(0xF),
        _ => None,
    }
}

unsafe fn load_rom(ram: &mut [u8; 4096]) -> bool {
    let mut cmdline = [0u8; 4096];
    let fd = libc::open(
        b"/proc/self/cmdline\0".as_ptr() as *const libc::c_char,
        libc::O_RDONLY,
    );
    if fd < 0 {
        return false;
    }
    let n = libc::read(fd, cmdline.as_mut_ptr() as *mut libc::c_void, cmdline.len());
    libc::close(fd);
    if n <= 0 {
        write_all(2, b"tiny-chip8: usage: tiny-chip8 <rom.ch8>\n");
        return false;
    }
    let data = &cmdline[..n as usize];
    let mut i = 0;
    while i < data.len() && data[i] != 0 {
        i += 1;
    }
    i += 1;
    if i >= data.len() || data[i] == 0 {
        write_all(2, b"tiny-chip8: usage: tiny-chip8 <rom.ch8>\n");
        return false;
    }
    let start = i;
    while i < data.len() && data[i] != 0 {
        i += 1;
    }
    let len = i - start;
    if len >= 256 {
        write_all(2, b"tiny-chip8: path too long\n");
        return false;
    }
    let mut path = [0u8; 256];
    path[..len].copy_from_slice(&data[start..i]);

    let fd = libc::open(path.as_ptr() as *const libc::c_char, libc::O_RDONLY);
    if fd < 0 {
        write_all(2, b"tiny-chip8: cannot open ROM\n");
        return false;
    }
    let mut total = 0usize;
    let max = ram.len() - 0x200;
    while total < max {
        let got = libc::read(
            fd,
            ram[0x200 + total..].as_mut_ptr() as *mut libc::c_void,
            max - total,
        );
        if got < 0 {
            libc::close(fd);
            write_all(2, b"tiny-chip8: cannot read ROM\n");
            return false;
        }
        if got == 0 {
            break;
        }
        total += got as usize;
    }
    libc::close(fd);
    if total == 0 {
        write_all(2, b"tiny-chip8: ROM is empty\n");
        return false;
    }
    true
}

unsafe fn read_keys(emu: &mut Emu) -> bool {
    let mut buf = [0u8; 32];
    let n = libc::read(0, buf.as_mut_ptr() as *mut libc::c_void, buf.len());
    if n <= 0 {
        return false;
    }
    for &b in &buf[..n as usize] {
        if b == 3 || b == 27 {
            return true;
        }
        if let Some(k) = key_of(b) {
            emu.keys[k] = true;
            if let Some(x) = emu.wait.take() {
                emu.v[x as usize] = k as u8;
            }
        }
    }
    false
}

unsafe fn enable_raw(orig: &mut libc::termios) -> bool {
    if libc::tcgetattr(0, orig) != 0 {
        return false;
    }
    let mut raw = *orig;
    raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
    raw.c_iflag &= !(libc::IXON | libc::ICRNL);
    raw.c_cc[libc::VMIN] = 0;
    raw.c_cc[libc::VTIME] = 0;
    libc::tcsetattr(0, libc::TCSANOW, &raw) == 0
}

#[inline(never)]
fn run() -> ! {
    let seed = unsafe { libc::time(core::ptr::null_mut()) as u64 };
    let mut emu = Emu::new(seed);
    unsafe {
        if !load_rom(&mut emu.ram) {
            libc::exit(1);
        }
        let mut orig: libc::termios = core::mem::zeroed();
        if !enable_raw(&mut orig) {
            write_all(2, b"tiny-chip8: stdin must be a terminal\n");
            libc::exit(1);
        }
        write_all(1, b"\x1b[2J\x1b[H\x1b[?25l");
        let mut next = now_ms();
        loop {
            let now = now_ms();
            let mut timeout = next - now;
            if timeout < 0 {
                timeout = 0;
            } else if timeout > 16 {
                timeout = 16;
            }
            let mut pfd = libc::pollfd {
                fd: 0,
                events: libc::POLLIN,
                revents: 0,
            };
            libc::poll(&mut pfd, 1, timeout as i32);
            if pfd.revents & libc::POLLIN != 0 && read_keys(&mut emu) {
                break;
            }
            let now = now_ms();
            if now >= next {
                if emu.wait.is_none() {
                    for _ in 0..10 {
                        emu.step();
                        if emu.wait.is_some() {
                            break;
                        }
                    }
                }
                if emu.delay > 0 {
                    emu.delay -= 1;
                }
                if emu.sound > 0 {
                    emu.sound -= 1;
                }
                render(&emu);
                emu.keys = [false; 16];
                next = now + 16;
            }
        }
        write_all(1, b"\x1b[?25h\x1b[0m\r\n");
        libc::tcsetattr(0, libc::TCSANOW, &orig);
        libc::exit(0);
    }
}

#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    core::arch::asm!(
        "and rsp, -16",
        "call {run}",
        run = sym run,
        options(noreturn),
    );
}
