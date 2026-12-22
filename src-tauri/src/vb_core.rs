/*
 * Omnis Native Nintendo Virtual Boy Core (rustual-boy-core — MIT/Apache-2.0)
 * Pure Rust built-in core: zero BIOS, 384x224 Crimson Eye display, 41.67 kHz stereo VSU audio.
 */
use rustual_boy_core::game_pad::Button;
use rustual_boy_core::rom::{Rom, MAX_ROM_SIZE, MIN_ROM_SIZE};
use rustual_boy_core::sinks::{AudioFrame, Sink, VideoFrame};
use rustual_boy_core::sram::Sram;
use rustual_boy_core::vip::{DISPLAY_RESOLUTION_X, DISPLAY_RESOLUTION_Y};
use rustual_boy_core::virtual_boy::VirtualBoy;
use rustual_boy_core::vsu::SAMPLE_RATE;

struct VideoSink {
    frame: Option<VideoFrame>,
}
impl Sink<VideoFrame> for VideoSink {
    fn append(&mut self, value: VideoFrame) {
        self.frame = Some(value);
    }
}

struct AudioSink {
    samples: Vec<i16>,
}
impl Sink<AudioFrame> for AudioSink {
    fn append(&mut self, value: AudioFrame) {
        if self.samples.len() < 4096 * 2 {
            self.samples.push(value.0);
            self.samples.push(value.1);
        }
    }
}

pub struct VbCore {
    vb: VirtualBoy,
    rom_bytes: Vec<u8>,
    fb_rgba: Vec<u8>,
    audio_buf: Vec<i16>,
}

impl VbCore {
    pub fn load_file(path: &str) -> Result<Self, String> {
        let mut raw = std::fs::read(path).map_err(|e| format!("failed to read Virtual Boy ROM: {e}"))?;
        if raw.is_empty() || raw.len() > MAX_ROM_SIZE {
            return Err("invalid Virtual Boy ROM size".to_string());
        }
        let target_len = raw.len().max(MIN_ROM_SIZE).next_power_of_two().min(MAX_ROM_SIZE);
        if raw.len() < target_len {
            // Mirror/pad into power-of-two size so homebrew ROMs load cleanly
            let orig = raw.len();
            raw.resize(target_len, 0);
            if orig >= 544 {
                // Keep V810 reset vector at end of ROM intact
                let tail = raw[orig - 544..orig].to_vec();
                raw[target_len - 544..target_len].copy_from_slice(&tail);
            }
        }
        Self::from_bytes(raw)
    }

    pub fn from_bytes(rom_bytes: Vec<u8>) -> Result<Self, String> {
        let rom = Rom::from_bytes(&rom_bytes).map_err(|e| format!("invalid Virtual Boy ROM: {e}"))?;
        let vb = VirtualBoy::new(rom, Sram::new());
        let w = DISPLAY_RESOLUTION_X as usize;
        let h = DISPLAY_RESOLUTION_Y as usize;
        Ok(Self {
            vb,
            rom_bytes,
            fb_rgba: vec![0u8; w * h * 4],
            audio_buf: Vec::with_capacity(2048),
        })
    }

    pub fn sample_rate(&self) -> i32 {
        SAMPLE_RATE as i32
    }

    pub fn reset(&mut self) {
        if let Ok(rom) = Rom::from_bytes(&self.rom_bytes) {
            self.vb = VirtualBoy::new(rom, Sram::new());
        }
    }

    pub fn set_input(&mut self, buttons: u32, lx: i16, ly: i16) {
        let gp = &mut self.vb.interconnect.game_pad;
        let b = |bit: u32| (buttons & (1u32 << bit)) != 0;
        gp.set_button_pressed(Button::LeftDPadUp, b(0) || ly < -12000);
        gp.set_button_pressed(Button::LeftDPadDown, b(1) || ly > 12000);
        gp.set_button_pressed(Button::LeftDPadLeft, b(2) || lx < -12000);
        gp.set_button_pressed(Button::LeftDPadRight, b(3) || lx > 12000);
        gp.set_button_pressed(Button::A, b(4));
        gp.set_button_pressed(Button::B, b(5));
        gp.set_button_pressed(Button::L, b(6));
        gp.set_button_pressed(Button::R, b(7));
        gp.set_button_pressed(Button::RightDPadUp, b(8));
        gp.set_button_pressed(Button::RightDPadDown, b(9));
        gp.set_button_pressed(Button::RightDPadLeft, b(10));
        gp.set_button_pressed(Button::RightDPadRight, b(11));
        gp.set_button_pressed(Button::Start, b(12));
        gp.set_button_pressed(Button::Select, b(13));
    }

    pub fn step_frame(&mut self) -> (u32, u32, &[u8], &[i16]) {
        let mut vsink = VideoSink { frame: None };
        let mut asink = AudioSink { samples: Vec::with_capacity(1800) };

        // 20 MHz CPU @ 50 Hz = 400,000 cycles per VIP frame; cap at 450,000 so display-off games never stall
        let mut cycles: u32 = 0;
        while vsink.frame.is_none() && cycles < 450_000 {
            let (c, halted) = self.vb.step(&mut vsink, &mut asink);
            cycles = cycles.saturating_add(c.max(1));
            if halted {
                cycles = cycles.saturating_add(16);
            }
        }

        if let Some((left, _right)) = vsink.frame {
            let pixels = (DISPLAY_RESOLUTION_X * DISPLAY_RESOLUTION_Y) as usize;
            let count = left.len().min(pixels);
            for i in 0..count {
                let v = left[i];
                let o = i * 4;
                // Authentic Virtual Boy Crimson Red LED phosphor tone
                self.fb_rgba[o] = v;
                self.fb_rgba[o + 1] = v / 14;
                self.fb_rgba[o + 2] = v / 10;
                self.fb_rgba[o + 3] = 255;
            }
        }

        self.audio_buf = asink.samples;
        (DISPLAY_RESOLUTION_X, DISPLAY_RESOLUTION_Y, &self.fb_rgba, &self.audio_buf)
    }

    pub fn wram(&self) -> &[u8] {
        self.vb.interconnect.wram.as_slice()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a minimal valid 4 KB V810 Virtual Boy ROM that initializes VIP display,
    /// writes a multi-shade red test pattern into Left Framebuffer 0, and loops.
    fn make_vb_test_rom() -> Vec<u8> {
        let mut rom = vec![0u8; 4096];
        let mut code: Vec<u16> = Vec::new();
        // Helper: MOVHI imm16, r0, rd (opcode 0x2F << 10 | rd << 5 | 0) -> rd = imm16 << 16
        let movhi = |code: &mut Vec<u16>, rd: u16, imm: u16| {
            code.push((0x2F << 10) | (rd << 5) | 0);
            code.push(imm);
        };
        // Helper: MOVEA imm16, rs, rd (opcode 0x28 << 10 | rd << 5 | rs)
        let movea = |code: &mut Vec<u16>, rd: u16, rs: u16, imm: u16| {
            code.push((0x28 << 10) | (rd << 5) | rs);
            code.push(imm);
        };
        // Helper: ST.H rd, disp16[rs] (opcode 0x35 << 10 | rd << 5 | rs)
        let sth = |code: &mut Vec<u16>, rd: u16, rs: u16, disp: u16| {
            code.push((0x35 << 10) | (rd << 5) | rs);
            code.push(disp);
        };
        // Helper: MOV imm5, rd (opcode 0x10 << 10 | rd << 5 | imm5)
        let mov_imm = |code: &mut Vec<u16>, rd: u16, imm5: u16| {
            code.push((0x10 << 10) | (rd << 5) | (imm5 & 0x1F));
        };

        // r1 = 0x00050000 (VIP regs base = 0x0005F800)
        movhi(&mut code, 1, 0x0006);
        movea(&mut code, 1, 1, 0xF800); // 0x00060000 - 0x0800 = 0x0005F800
        // BRTA (0x24) = 0x20, BRTB (0x26) = 0x40, BRTC (0x28) = 0x60, REST (0x2A) = 0x00
        movea(&mut code, 2, 0, 0x0020);
        sth(&mut code, 2, 1, 0x0024);
        movea(&mut code, 2, 0, 0x0040);
        sth(&mut code, 2, 1, 0x0026);
        movea(&mut code, 2, 0, 0x0060);
        sth(&mut code, 2, 1, 0x0028);
        // FRMCYC (0x2E) = 0
        mov_imm(&mut code, 2, 0);
        sth(&mut code, 2, 1, 0x002E);
        // DPCTRL (0x22) = 0x0302 (DISP | RE | SYNCE; bit 0 DPRST = 0!)
        movea(&mut code, 2, 0, 0x0302);
        sth(&mut code, 2, 1, 0x0022);

        // Fill BOTH Left Framebuffer 0 (0x0000..0x6000) and Left Framebuffer 1 (0x8000..0xE000)
        // with 4 distinct 2-bit pixel shades (0xE4E4 -> 0, 1, 2, 3)
        mov_imm(&mut code, 3, 0);
        movhi(&mut code, 4, 0x0001);
        movea(&mut code, 4, 4, 0xE000); // 0x0000E000 (0x10000 - 0x2000)
        movea(&mut code, 5, 0, 0xE4E4u16);
        let loop_idx = code.len();
        sth(&mut code, 5, 3, 0);
        // ADD imm5=2, r3 (opcode 0x11)
        code.push((0x11 << 10) | (3 << 5) | 2);
        // CMP r4, r3 (opcode 0x03) -> r3 - r4
        code.push((0x03 << 10) | (3 << 5) | 4);
        // BLT disp9 (cond = 0b0110 = 6)
        let cur_idx = code.len();
        let disp = ((loop_idx as isize - cur_idx as isize) * 2) as i16;
        code.push(0x8000 | (0x06 << 9) | ((disp as u16) & 0x01FF));

        // Infinite spin loop: BR 0 (cond = 0x05 -> 0x8A00)
        code.push(0x8000 | (0x05 << 9));

        // Place code at ROM offset 0 (mapped at 0x07FFF000)
        for (i, w) in code.iter().enumerate() {
            rom[i * 2] = (*w & 0xFF) as u8;
            rom[i * 2 + 1] = (*w >> 8) as u8;
        }

        // V810 reset vector is at 0xFFFFFFF0 -> ROM offset (4096 - 16) = 0x0FF0
        // Put JR disp26 jumping back to ROM offset 0 (-0x0FF0)
        let jr_disp: i32 = -0x0FF0;
        let hi = (0x2Au16 << 10) | (((jr_disp >> 16) as u16) & 0x03FF);
        let lo = (jr_disp & 0xFFFF) as u16;
        rom[0x0FF0] = (hi & 0xFF) as u8;
        rom[0x0FF1] = (hi >> 8) as u8;
        rom[0x0FF2] = (lo & 0xFF) as u8;
        rom[0x0FF3] = (lo >> 8) as u8;
        rom
    }

    #[test]
    fn vb_renders_real_crimson_frames() {
        let mut core = VbCore::from_bytes(make_vb_test_rom()).expect("load vb rom");
        let mut non_black = 0usize;
        let mut colors = std::collections::HashSet::new();
        let t0 = std::time::Instant::now();
        for _ in 0..10 {
            let (w, h, fb, _aud) = core.step_frame();
            assert_eq!(w, 384);
            assert_eq!(h, 224);
            let mut lit = 0usize;
            for px in fb.chunks_exact(4) {
                let rgb = ((px[0] as u32) << 16) | ((px[1] as u32) << 8) | (px[2] as u32);
                colors.insert(rgb);
                if px[0] > 0 { lit += 1; }
            }
            if lit > 0 { non_black += 1; }
        }
        let fps = 10.0 / t0.elapsed().as_secs_f64();
        println!("PASS sys=vb frames=10 nonEmpty={} res=384x224 colors={} sr={} fps={:.1}",
            non_black, colors.len(), core.sample_rate(), fps);
        assert!(non_black >= 5, "expected real lit Virtual Boy frames, got {}", non_black);
        assert!(colors.len() >= 3, "expected multiple red shades, got {}", colors.len());
    }
}
