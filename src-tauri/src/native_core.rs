use std::ffi::{c_char, c_float, c_int, c_void, CStr, CString};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, OnceLock};
use std::thread;

use crate::core_manager::{self, CoreKind};
use crate::vb_core::VbCore;

type HMODULE = *mut c_void;
type FARPROC = *const c_void;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(lpLibFileName: *const u16) -> HMODULE;
    fn GetProcAddress(hModule: HMODULE, lpProcName: *const c_char) -> FARPROC;
}

type FnLoad = unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, *mut c_char, c_int) -> c_int;
type FnLoadLibretro = unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, *const c_char, *mut c_char, c_int) -> c_int;
type FnUnload = unsafe extern "C" fn();
type FnReset = unsafe extern "C" fn();
type FnSetInput = unsafe extern "C" fn(u32, i16, i16, c_float, c_float, c_int);
type FnSetInputEx = unsafe extern "C" fn(u32, i16, i16, i16, i16, i16, i16, c_float, c_float, c_int);
type FnSetVideoOpts = unsafe extern "C" fn(c_int, c_int);
type FnSetCustomTextures = unsafe extern "C" fn(c_int);
type FnSetRunAhead = unsafe extern "C" fn(c_int);
type FnSetNetP2 = unsafe extern "C" fn(c_int, u32, i16, i16, i16, i16);
type FnStateSaveBuf = unsafe extern "C" fn(*mut u8, u32, *mut u32) -> c_int;
type FnStateLoadBuf = unsafe extern "C" fn(*const u8, u32) -> c_int;
type FnRamSize = unsafe extern "C" fn() -> u32;
type FnRamBase = unsafe extern "C" fn() -> u32;
type FnRamRead = unsafe extern "C" fn(u32, *mut u8, u32) -> u32;
type FnRamWrite = unsafe extern "C" fn(u32, u8) -> c_int;
type FnSaveState = unsafe extern "C" fn(*const c_char) -> c_int;
type FnLoadState = unsafe extern "C" fn(*const c_char) -> c_int;
type FnDiscCount = unsafe extern "C" fn() -> c_int;
type FnDiscIndex = unsafe extern "C" fn() -> c_int;
type FnDiscSwap  = unsafe extern "C" fn(c_int) -> c_int;
type FnCheatReset = unsafe extern "C" fn();
type FnCheatSet   = unsafe extern "C" fn(c_int, c_int, *const c_char) -> c_int;
type FnRewindPop  = unsafe extern "C" fn() -> c_int;
type FnStep = unsafe extern "C" fn(*mut c_int, *mut c_int, *mut c_int) -> c_int;
type FnFbPtr = unsafe extern "C" fn() -> *const u8;
type FnAudioPtr = unsafe extern "C" fn() -> *const i16;
type FnSampleRate = unsafe extern "C" fn() -> c_int;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OmnisPadState {
    pub count: i32,
    pub active_index: i32,
    pub name: [u8; 128],
    pub kind: [u8; 16],
    pub buttons: u32,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
    pub lt: i16,
    pub rt: i16,
}

impl Default for OmnisPadState {
    fn default() -> Self {
        Self {
            count: 0,
            active_index: -1,
            name: [0; 128],
            kind: [0; 16],
            buttons: 0,
            lx: 0,
            ly: 0,
            rx: 0,
            ry: 0,
            lt: 0,
            rt: 0,
        }
    }
}

type FnPadPoll = unsafe extern "C" fn(c_int, *mut OmnisPadState) -> c_int;
type FnPadList = unsafe extern "C" fn(*mut c_char, c_int) -> c_int;

type FnRaLogin = unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, *mut c_char, c_int) -> c_int;
type FnRaLogout = unsafe extern "C" fn();
type FnRaSetOptions = unsafe extern "C" fn(c_int, c_int);
type FnRaLoadGame = unsafe extern "C" fn(*const c_char, *const c_char, c_int, *mut c_char, c_int) -> c_int;
type FnRaUnloadGame = unsafe extern "C" fn();
type FnRaPollState = unsafe extern "C" fn(*mut c_char, c_int) -> c_int;
type FnRaGetAchievements = unsafe extern "C" fn(*mut c_char, c_int) -> c_int;
type FnRaTickExtRam = unsafe extern "C" fn(*const u8, u32);

struct RaApi {
    login: FnRaLogin,
    logout: FnRaLogout,
    set_options: FnRaSetOptions,
    load_game: FnRaLoadGame,
    unload_game: FnRaUnloadGame,
    poll_state: FnRaPollState,
    get_achievements: FnRaGetAchievements,
    tick_ext_ram: Option<FnRaTickExtRam>,
}
unsafe impl Send for RaApi {}
unsafe impl Sync for RaApi {}

fn ra_api() -> Result<&'static RaApi, String> {
    static RA: OnceLock<Result<RaApi, String>> = OnceLock::new();
    let res = RA.get_or_init(|| {
        let path = find_native_dll().ok_or_else(|| "omnis_native.dll not found".to_string())?;
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        unsafe {
            let hmod = LoadLibraryW(wide.as_ptr());
            if hmod.is_null() {
                return Err(format!("LoadLibraryW failed for {}", path.display()));
            }
            Ok(RaApi {
                login: load_sym(hmod, b"omnis_ra_login\0")?,
                logout: load_sym(hmod, b"omnis_ra_logout\0")?,
                set_options: load_sym(hmod, b"omnis_ra_set_options\0")?,
                load_game: load_sym(hmod, b"omnis_ra_load_game\0")?,
                unload_game: load_sym(hmod, b"omnis_ra_unload_game\0")?,
                poll_state: load_sym(hmod, b"omnis_ra_poll_state\0")?,
                get_achievements: load_sym(hmod, b"omnis_ra_get_achievements\0")?,
                tick_ext_ram: load_sym(hmod, b"omnis_ra_tick_ext_ram\0").ok(),
            })
        }
    });
    res.as_ref().map_err(|e| e.clone())
}

struct NativeApi {
    _hmod: HMODULE,
    load: FnLoad,
    load_libretro: Option<FnLoadLibretro>,
    unload: FnUnload,
    reset: FnReset,
    set_input: FnSetInput,
    set_input_ex: Option<FnSetInputEx>,
    set_video_opts: Option<FnSetVideoOpts>,
    set_custom_textures: Option<FnSetCustomTextures>,
    set_runahead: Option<FnSetRunAhead>,
    set_net_p2: Option<FnSetNetP2>,
    state_save_buf: Option<FnStateSaveBuf>,
    state_load_buf: Option<FnStateLoadBuf>,
    ram_size: Option<FnRamSize>,
    ram_base: Option<FnRamBase>,
    ram_read: Option<FnRamRead>,
    ram_write: Option<FnRamWrite>,
    save_state: Option<FnSaveState>,
    load_state: Option<FnLoadState>,
    disc_count: Option<FnDiscCount>,
    disc_index: Option<FnDiscIndex>,
    disc_swap: Option<FnDiscSwap>,
    cheat_reset: Option<FnCheatReset>,
    cheat_set: Option<FnCheatSet>,
    rewind_pop: Option<FnRewindPop>,
    step: FnStep,
    fb_ptr: FnFbPtr,
    audio_ptr: FnAudioPtr,
    sample_rate: FnSampleRate,
    pad_poll: Option<FnPadPoll>,
    pad_list: Option<FnPadList>,
}

fn find_native_dll() -> Option<PathBuf> {
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            cands.push(dir.join("omnis_native.dll"));
            cands.push(dir.join("resources").join("omnis_native.dll"));
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        let h = PathBuf::from(home);
        cands.push(h.join("omnis-app").join("src-tauri").join("omnis_native.dll"));
        cands.push(h.join("omnis").join("reference").join("ares").join("build_omnis").join("omnis_bridge").join("omnis_native.dll"));
    }
    cands.into_iter().find(|p| p.is_file())
}

unsafe fn load_sym<T>(hmod: HMODULE, name: &[u8]) -> Result<T, String> {
    let p = GetProcAddress(hmod, name.as_ptr() as *const c_char);
    if p.is_null() {
        return Err(format!("missing symbol {}", String::from_utf8_lossy(name)));
    }
    Ok(std::mem::transmute_copy(&p))
}

fn open_api() -> Result<NativeApi, String> {
    let path = find_native_dll().ok_or_else(|| "omnis_native.dll not found next to omnis.exe".to_string())?;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    unsafe {
        let hmod = LoadLibraryW(wide.as_ptr());
        if hmod.is_null() {
            return Err(format!("LoadLibraryW failed for {}", path.display()));
        }
        Ok(NativeApi {
            _hmod: hmod,
            load: load_sym(hmod, b"omnis_load\0")?,
            load_libretro: load_sym(hmod, b"omnis_load_libretro\0").ok(),
            unload: load_sym(hmod, b"omnis_unload\0")?,
            reset: load_sym(hmod, b"omnis_reset\0")?,
            set_input: load_sym(hmod, b"omnis_set_input\0")?,
            set_input_ex: load_sym(hmod, b"omnis_set_input_ex\0").ok(),
            set_video_opts: load_sym(hmod, b"omnis_set_video_opts\0").ok(),
            set_custom_textures: load_sym(hmod, b"omnis_set_custom_textures\0").ok(),
            set_runahead: load_sym(hmod, b"omnis_set_runahead\0").ok(),
            set_net_p2: load_sym(hmod, b"omnis_set_net_p2\0").ok(),
            state_save_buf: load_sym(hmod, b"omnis_state_save_buf\0").ok(),
            state_load_buf: load_sym(hmod, b"omnis_state_load_buf\0").ok(),
            ram_size: load_sym(hmod, b"omnis_ram_size\0").ok(),
            ram_base: load_sym(hmod, b"omnis_ram_base\0").ok(),
            ram_read: load_sym(hmod, b"omnis_ram_read\0").ok(),
            ram_write: load_sym(hmod, b"omnis_ram_write\0").ok(),
            save_state: load_sym(hmod, b"omnis_save_state\0").ok(),
            load_state: load_sym(hmod, b"omnis_load_state\0").ok(),
            disc_count: load_sym(hmod, b"omnis_disc_count\0").ok(),
            disc_index: load_sym(hmod, b"omnis_disc_index\0").ok(),
            disc_swap: load_sym(hmod, b"omnis_disc_swap\0").ok(),
            cheat_reset: load_sym(hmod, b"omnis_cheat_reset\0").ok(),
            cheat_set: load_sym(hmod, b"omnis_cheat_set\0").ok(),
            rewind_pop: load_sym(hmod, b"omnis_rewind_pop\0").ok(),
            step: load_sym(hmod, b"omnis_step\0")?,
            fb_ptr: load_sym(hmod, b"omnis_fb_ptr\0")?,
            audio_ptr: load_sym(hmod, b"omnis_audio_ptr\0")?,
            sample_rate: load_sym(hmod, b"omnis_sample_rate\0")?,
            pad_poll: load_sym(hmod, b"omnis_pad_poll\0").ok(),
            pad_list: load_sym(hmod, b"omnis_pad_list\0").ok(),
        })
    }
}

pub fn auto_find_bios(sys: &str, custom: Option<&str>) -> Option<String> {
    if let Some(c) = custom {
        let trimmed = c.trim();
        if !trimmed.is_empty() && Path::new(trimmed).is_file() {
            return Some(trimmed.to_string());
        }
    }
    let names: &[&str] = match sys {
        "ps1"    => &["scph5501.bin", "scph1001.bin", "scph5500.bin", "scph5502.bin", "scph7001.bin", "psxonpsp660.bin", "ps1_rom.bin"],
        "a52"    => &["5200.rom", "atari5200.rom", "5200.bin"],
        "cv"     => &["coleco.rom", "colecovision.rom", "coleco.bin"],
        "msx"    => &["msx.rom", "cbios_main_msx1.rom", "msx1.rom", "msx2.rom"],
        "neogeo" => &["aes.zip", "neogeo.zip"],
        "ngp"    => &["ngpc.rom", "ngp.rom", "ngpc_bios.rom", "ngp_bios.rom"],
        "lynx"   => &["lynxboot.img", "lynx.rom"],
        "o2"     => &["o2rom.bin", "c52.bin", "g7400.bin", "jopac.bin"],
        "mcd"      => &["bios_cd_u.bin", "us_scd1_9210.bin", "us_scd2_9306.bin", "bios_cd_e.bin", "bios_cd_j.bin"],
        "sat"      => &["sega_101.bin", "mpr-17933.bin", "saturn_bios.bin"],
        "c64"      => &["c64.rom", "kernal.rom", "kernal"],
        "a78"      => &["7800.rom", "7800 bios (u).rom", "a7800.rom"],
        "pokemini" => &["bios.min", "pokemini.rom"],
        "cpc"      => &["cpc6128.rom", "cpc464.rom", "cpc_os.rom"],
        "vic20"    => &["vic20.rom", "vic20_kernal.rom"],
        _          => return None,
    };
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    let appdata = std::env::var("APPDATA").unwrap_or_default();
    let dirs = [
        core_manager::bios_folder_path(),
        Path::new(&home).join("Documents").join("Omnis").join("bios"),
        Path::new(&appdata).join("Omnis").join("bios"),
        Path::new(&appdata).join("Omnis").join("system"),
        Path::new(&home).join("tools").join("BizHawk").join("Firmware"),
        Path::new(&home).join("Downloads"),
    ];
    for dir in &dirs {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_file() { continue; }
                let fname = e.file_name().to_string_lossy().to_lowercase();
                if names.iter().any(|n| *n == fname) {
                    return Some(p.to_string_lossy().into_owned());
                }
            }
        }
    }
    None
}

enum Cmd {
    Load {
        sys: String,
        path: String,
        bios: String,
        res_scale: i32,
        widescreen: bool,
        custom_textures: bool,
        run_ahead: i32,
        reply: mpsc::Sender<Result<i32, String>>,
    },
    SetRunAhead {
        frames: i32,
        reply: mpsc::Sender<Result<(), String>>,
    },
    RamDump {
        reply: mpsc::Sender<Result<(u32, Vec<u8>), String>>,
    },
    RamWrite {
        offset: u32,
        val: u8,
        reply: mpsc::Sender<Result<(), String>>,
    },
    Step {
        buttons: u32,
        lx: i16,
        ly: i16,
        rx: i16,
        ry: i16,
        lt: i16,
        rt: i16,
        tx: f32,
        ty: f32,
        touch_down: bool,
        reply: mpsc::Sender<Result<Vec<u8>, String>>,
    },
    SaveState {
        path: String,
        reply: mpsc::Sender<Result<(), String>>,
    },
    LoadState {
        path: String,
        reply: mpsc::Sender<Result<(), String>>,
    },
    DiscInfo {
        reply: mpsc::Sender<Result<(i32, i32), String>>,
    },
    DiscSwap {
        index: i32,
        reply: mpsc::Sender<Result<(), String>>,
    },
    ApplyCheats {
        cheats: Vec<(bool, String)>,
        reply: mpsc::Sender<Result<i32, String>>,
    },
    RewindPop {
        reply: mpsc::Sender<Result<bool, String>>,
    },
    Reset {
        reply: mpsc::Sender<Result<(), String>>,
    },
    Unload {
        reply: mpsc::Sender<Result<(), String>>,
    },
    PadPoll {
        index: i32,
        reply: mpsc::Sender<Result<OmnisPadState, String>>,
    },
    PadList {
        reply: mpsc::Sender<Result<String, String>>,
    },
}

fn worker_tx() -> &'static mpsc::Sender<Cmd> {
    static TX: OnceLock<mpsc::Sender<Cmd>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Cmd>();
        thread::Builder::new()
            .name("omnis-native-core".into())
            .stack_size(16 * 1024 * 1024)
            .spawn(move || {
                let mut api: Option<NativeApi> = None;
                let mut vb_core: Option<VbCore> = None;
                fn ensure(api: &mut Option<NativeApi>) -> Result<&NativeApi, String> {
                    if api.is_none() {
                        *api = Some(open_api()?);
                    }
                    Ok(api.as_ref().unwrap())
                }

                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        Cmd::Load { sys, path, bios, res_scale, widescreen, custom_textures, run_ahead, reply } => {
                            vb_core = None;
                            // Check if user selected (or system requires) a downloaded runtime Libretro core
                            if let Some((spec, core_path)) = core_manager::resolve_active_runtime_core(&sys) {
                                if spec.kind == CoreKind::Libretro {
                                    let res = ensure(&mut api).and_then(|a| {
                                        if let Some(sct) = a.set_custom_textures {
                                            unsafe { sct(if custom_textures { 1 } else { 0 }) };
                                        }
                                        if let Some(svo) = a.set_video_opts {
                                            unsafe { svo(res_scale as c_int, if widescreen { 1 } else { 0 }) };
                                        }
                                        if let Some(sra) = a.set_runahead {
                                            unsafe { sra(0) };
                                        }
                                        let Some(load_lr) = a.load_libretro else {
                                            return Err("omnis_native.dll missing libretro host".to_string());
                                        };
                                        let c_dll = CString::new(core_path.to_string_lossy().as_ref()).map_err(|_| "bad core dll")?;
                                        let c_path = CString::new(path.as_str()).map_err(|_| "bad path")?;
                                        let sys_d = core_manager::system_dir();
                                        let sav_d = core_manager::saves_dir();
                                        let c_sys = CString::new(sys_d.to_string_lossy().as_ref()).map_err(|_| "bad sys dir")?;
                                        let c_sav = CString::new(sav_d.to_string_lossy().as_ref()).map_err(|_| "bad save dir")?;
                                        let mut err_buf = [0u8; 512];
                                        let ok = unsafe {
                                            load_lr(
                                                c_dll.as_ptr(),
                                                c_path.as_ptr(),
                                                c_sys.as_ptr(),
                                                c_sav.as_ptr(),
                                                err_buf.as_mut_ptr() as *mut c_char,
                                                err_buf.len() as c_int,
                                            )
                                        };
                                        if ok != 0 {
                                            Ok(unsafe { (a.sample_rate)() })
                                        } else {
                                            let msg = unsafe {
                                                CStr::from_ptr(err_buf.as_ptr() as *const c_char)
                                                    .to_string_lossy()
                                                    .into_owned()
                                            };
                                            Err(if msg.is_empty() { format!("{} failed to load game", spec.name) } else { msg })
                                        }
                                    });
                                    let _ = reply.send(res);
                                    continue;
                                }
                            }
                            if sys == "vb" {
                                if let Some(ref a) = api {
                                    unsafe { (a.unload)() };
                                }
                                let res = VbCore::load_file(&path).map(|c| {
                                    let sr = c.sample_rate();
                                    vb_core = Some(c);
                                    sr
                                });
                                let _ = reply.send(res);
                                continue;
                            }
                            let res = ensure(&mut api).and_then(|a| {
                                if let Some(sct) = a.set_custom_textures {
                                    unsafe { sct(if custom_textures { 1 } else { 0 }) };
                                }
                                if let Some(svo) = a.set_video_opts {
                                    unsafe { svo(res_scale as c_int, if widescreen { 1 } else { 0 }) };
                                }
                                if let Some(sra) = a.set_runahead {
                                    unsafe { sra(run_ahead as c_int) };
                                }
                                let c_sys = CString::new(sys).map_err(|_| "bad sys")?;
                                let c_path = CString::new(path).map_err(|_| "bad path")?;
                                let c_bios = CString::new(bios).map_err(|_| "bad bios")?;
                                let mut err_buf = [0u8; 512];
                                let ok = unsafe {
                                    (a.load)(
                                        c_sys.as_ptr(),
                                        c_path.as_ptr(),
                                        c_bios.as_ptr(),
                                        err_buf.as_mut_ptr() as *mut c_char,
                                        err_buf.len() as c_int,
                                    )
                                };
                                if ok != 0 {
                                    let sr = unsafe { (a.sample_rate)() };
                                    Ok(sr)
                                } else {
                                    let msg = unsafe {
                                        CStr::from_ptr(err_buf.as_ptr() as *const c_char)
                                            .to_string_lossy()
                                            .into_owned()
                                    };
                                    Err(if msg.is_empty() { "failed to load native core".into() } else { msg })
                                }
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::Step { buttons, lx, ly, rx, ry, lt, rt, tx, ty, touch_down, reply } => {
                            if let Some(ref mut vb) = vb_core {
                                vb.set_input(buttons, lx, ly);
                                let (w, h, fb, aud) = vb.step_frame();
                                let af_u = aud.len() / 2;
                                let fb_bytes = fb.len();
                                let aud_bytes = af_u * 2 * 2;
                                let mut out = Vec::with_capacity(16 + fb_bytes + aud_bytes);
                                out.extend_from_slice(&w.to_le_bytes());
                                out.extend_from_slice(&h.to_le_bytes());
                                out.extend_from_slice(&(af_u as u32).to_le_bytes());
                                out.extend_from_slice(&0u32.to_le_bytes());
                                out.extend_from_slice(fb);
                                if aud_bytes > 0 {
                                    let ptr = aud.as_ptr() as *const u8;
                                    out.extend_from_slice(unsafe { std::slice::from_raw_parts(ptr, aud_bytes) });
                                }
                                if let Ok(ra) = ra_api() {
                                    if let Some(tick) = ra.tick_ext_ram {
                                        let wram = vb.wram();
                                        unsafe { tick(wram.as_ptr(), wram.len() as u32) };
                                    }
                                }
                                let _ = reply.send(Ok(out));
                                continue;
                            }
                            let res = ensure(&mut api).and_then(|a| unsafe {
                                let hook = crate::netplay::on_frame_step(crate::netplay::NetPad {
                                    buttons, lx, ly, rx, ry,
                                });
                                if let Some(ref st_bytes) = hook.incoming_state {
                                    if let Some(load_buf) = a.state_load_buf {
                                        load_buf(st_bytes.as_ptr(), st_bytes.len() as u32);
                                    }
                                }
                                if let Some(set_p2) = a.set_net_p2 {
                                    if hook.active {
                                        set_p2(1, hook.p2_pad.buttons, hook.p2_pad.lx, hook.p2_pad.ly, hook.p2_pad.rx, hook.p2_pad.ry);
                                    } else if let Some(rc_pad) = crate::remote_coop::current_p2_pad() {
                                        set_p2(1, rc_pad.buttons, rc_pad.lx, rc_pad.ly, rc_pad.rx, rc_pad.ry);
                                    } else {
                                        set_p2(0, 0, 0, 0, 0, 0);
                                    }
                                }
                                let (p1_b, p1_lx, p1_ly, p1_rx, p1_ry) = if let Some(ov) = hook.p1_override {
                                    (ov.buttons, ov.lx, ov.ly, ov.rx, ov.ry)
                                } else {
                                    (buttons, lx, ly, rx, ry)
                                };
                                if let Some(ex) = a.set_input_ex {
                                    ex(p1_b, p1_lx, p1_ly, p1_rx, p1_ry, lt, rt, tx, ty, if touch_down { 1 } else { 0 });
                                } else {
                                    (a.set_input)(p1_b, p1_lx, p1_ly, tx, ty, if touch_down { 1 } else { 0 });
                                }
                                let mut w: c_int = 0;
                                let mut h: c_int = 0;
                                let mut af: c_int = 0;
                                let ok = (a.step)(&mut w, &mut h, &mut af);
                                if ok == 0 {
                                    return Err("core not loaded".into());
                                }
                                if hook.should_push_state {
                                    if let Some(save_buf) = a.state_save_buf {
                                        let mut sbuf = vec![0u8; 8 * 1024 * 1024];
                                        let mut out_sz: u32 = 0;
                                        if save_buf(sbuf.as_mut_ptr(), sbuf.len() as u32, &mut out_sz) != 0 && out_sz > 0 {
                                            crate::netplay::send_state_snapshot(&sbuf[..out_sz as usize]);
                                        }
                                    }
                                }
                                let w_u = w.max(0) as usize;
                                let h_u = h.max(0) as usize;
                                let af_u = af.max(0) as usize;
                                let fb_ptr = (a.fb_ptr)();
                                let fb_bytes = if !fb_ptr.is_null() && w_u > 0 && h_u > 0 {
                                    w_u * h_u * 4
                                } else {
                                    0
                                };
                                let aud_ptr = (a.audio_ptr)();
                                let aud_bytes = if !aud_ptr.is_null() && af_u > 0 {
                                    af_u * 2 * 2
                                } else {
                                    0
                                };

                                let mut out = Vec::with_capacity(16 + fb_bytes + aud_bytes);
                                out.extend_from_slice(&(if fb_bytes > 0 { w_u as u32 } else { 0 }).to_le_bytes());
                                out.extend_from_slice(&(if fb_bytes > 0 { h_u as u32 } else { 0 }).to_le_bytes());
                                out.extend_from_slice(&(if aud_bytes > 0 { af_u as u32 } else { 0 }).to_le_bytes());
                                out.extend_from_slice(&0u32.to_le_bytes());
                                if fb_bytes > 0 {
                                    out.extend_from_slice(std::slice::from_raw_parts(fb_ptr, fb_bytes));
                                }
                                if aud_bytes > 0 {
                                    out.extend_from_slice(std::slice::from_raw_parts(aud_ptr as *const u8, aud_bytes));
                                }
                                Ok(out)
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::SaveState { path, reply } => {
                            let res = ensure(&mut api).and_then(|a| {
                                let Some(f) = a.save_state else {
                                    return Err("save states unavailable in native DLL".into());
                                };
                                let c_p = CString::new(path).map_err(|_| "bad state path")?;
                                if unsafe { f(c_p.as_ptr()) } != 0 {
                                    Ok(())
                                } else {
                                    Err("this core does not support save states yet".into())
                                }
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::LoadState { path, reply } => {
                            let res = ensure(&mut api).and_then(|a| {
                                let Some(f) = a.load_state else {
                                    return Err("save states unavailable in native DLL".into());
                                };
                                let c_p = CString::new(path).map_err(|_| "bad state path")?;
                                if unsafe { f(c_p.as_ptr()) } != 0 {
                                    Ok(())
                                } else {
                                    Err("no save state found in this slot".into())
                                }
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::Reset { reply } => {
                            if let Some(ref mut vb) = vb_core {
                                vb.reset();
                                let _ = reply.send(Ok(()));
                                continue;
                            }
                            let res = ensure(&mut api).map(|a| unsafe { (a.reset)() });
                            let _ = reply.send(res);
                        }
                        Cmd::Unload { reply } => {
                            vb_core = None;
                            let res = if let Some(ref a) = api {
                                unsafe { (a.unload)() };
                                Ok(())
                            } else {
                                Ok(())
                            };
                            let _ = reply.send(res);
                        }
                        Cmd::PadPoll { index, reply } => {
                            let res = ensure(&mut api).and_then(|a| {
                                let Some(f) = a.pad_poll else {
                                    return Ok(OmnisPadState::default());
                                };
                                let mut st = OmnisPadState::default();
                                unsafe { f(index as c_int, &mut st) };
                                Ok(st)
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::PadList { reply } => {
                            let res = ensure(&mut api).and_then(|a| {
                                let Some(f) = a.pad_list else {
                                    return Ok("[]".to_string());
                                };
                                let mut buf = [0u8; 4096];
                                unsafe { f(buf.as_mut_ptr() as *mut c_char, buf.len() as c_int) };
                                let s = unsafe {
                                    CStr::from_ptr(buf.as_ptr() as *const c_char)
                                        .to_string_lossy()
                                        .into_owned()
                                };
                                Ok(if s.is_empty() { "[]".to_string() } else { s })
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::DiscInfo { reply } => {
                            let res = ensure(&mut api).map(|a| {
                                let cnt = a.disc_count.map(|f| unsafe { f() }).unwrap_or(0);
                                let idx = a.disc_index.map(|f| unsafe { f() }).unwrap_or(0);
                                (cnt, idx)
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::DiscSwap { index, reply } => {
                            let res = ensure(&mut api).and_then(|a| {
                                let Some(f) = a.disc_swap else {
                                    return Err("disc swap unavailable".into());
                                };
                                let ok = unsafe { f(index as c_int) };
                                if ok != 0 { Ok(()) } else { Err("disc swap failed".into()) }
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::ApplyCheats { cheats, reply } => {
                            let res = ensure(&mut api).map(|a| {
                                if let Some(rst) = a.cheat_reset { unsafe { rst() }; }
                                let mut applied = 0i32;
                                if let Some(set) = a.cheat_set {
                                    for (i, (en, code)) in cheats.iter().enumerate() {
                                        if let Ok(cc) = CString::new(code.as_str()) {
                                            if unsafe { set(i as c_int, if *en { 1 } else { 0 }, cc.as_ptr()) } != 0 {
                                                applied += 1;
                                            }
                                        }
                                    }
                                }
                                applied
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::RewindPop { reply } => {
                            let res = ensure(&mut api).map(|a| {
                                a.rewind_pop.map(|f| unsafe { f() != 0 }).unwrap_or(false)
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::SetRunAhead { frames, reply } => {
                            let res = ensure(&mut api).map(|a| {
                                if let Some(sra) = a.set_runahead {
                                    unsafe { sra(frames as c_int) };
                                }
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::RamDump { reply } => {
                            if let Some(ref vb) = vb_core {
                                let _ = reply.send(Ok((0, vb.wram().to_vec())));
                                continue;
                            }
                            let res = ensure(&mut api).and_then(|a| {
                                let (Some(fsz), Some(frd)) = (a.ram_size, a.ram_read) else {
                                    return Err("RAM scanner unavailable in native DLL".into());
                                };
                                let sz = unsafe { fsz() } as usize;
                                if sz == 0 {
                                    return Err("Active core has no scannable RAM".into());
                                }
                                let base = a.ram_base.map(|f| unsafe { f() }).unwrap_or(0);
                                let mut buf = vec![0u8; sz];
                                let got = unsafe { frd(0, buf.as_mut_ptr(), sz as u32) } as usize;
                                buf.truncate(got);
                                Ok((base, buf))
                            });
                            let _ = reply.send(res);
                        }
                        Cmd::RamWrite { offset, val, reply } => {
                            let res = ensure(&mut api).and_then(|a| {
                                let Some(fwr) = a.ram_write else {
                                    return Err("RAM poke unavailable".into());
                                };
                                if unsafe { fwr(offset, val) } != 0 {
                                    Ok(())
                                } else {
                                    Err("failed to poke address".into())
                                }
                            });
                            let _ = reply.send(res);
                        }
                    }
                }
            })
            .expect("failed to spawn omnis-native-core thread");
        tx
    })
}

pub fn load(sys: String, path: String, bios_path: Option<String>, res_scale: i32, widescreen: bool, custom_textures: bool, run_ahead: i32) -> Result<i32, String> {
    let bios = auto_find_bios(&sys, bios_path.as_deref()).unwrap_or_else(|| bios_path.unwrap_or_default());
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::Load { sys, path, bios, res_scale, widescreen, custom_textures, run_ahead, reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn set_runahead(frames: i32) -> Result<(), String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::SetRunAhead { frames, reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn ram_dump() -> Result<(u32, Vec<u8>), String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::RamDump { reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn ram_write(offset: u32, val: u8) -> Result<(), String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::RamWrite { offset, val, reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn step(buttons: u32, lx: i16, ly: i16, rx: i16, ry: i16, lt: i16, rt: i16, tx: f32, ty: f32, touch_down: bool) -> Result<Vec<u8>, String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::Step { buttons, lx, ly, rx, ry, lt, rt, tx, ty, touch_down, reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn save_state(path: String) -> Result<(), String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::SaveState { path, reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn load_state(path: String) -> Result<(), String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::LoadState { path, reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn disc_info() -> Result<(i32, i32), String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::DiscInfo { reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn disc_swap(index: i32) -> Result<(), String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::DiscSwap { index, reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn apply_cheats(cheats: Vec<(bool, String)>) -> Result<i32, String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::ApplyCheats { cheats, reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn rewind_pop() -> Result<bool, String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::RewindPop { reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn ra_tick_ext_ram(data: &[u8]) {
    if data.is_empty() { return; }
    if let Ok(api) = ra_api() {
        if let Some(tick) = api.tick_ext_ram {
            unsafe { tick(data.as_ptr(), data.len() as u32) };
        }
    }
}

pub fn reset() -> Result<(), String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::Reset { reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

pub fn unload() -> Result<(), String> {
    let (rtx, rrx) = mpsc::channel();
    worker_tx()
        .send(Cmd::Unload { reply: rtx })
        .map_err(|_| "native core worker unavailable".to_string())?;
    rrx.recv().map_err(|_| "native core worker dropped".to_string())?
}

fn cbuf_to_string(buf: &[u8]) -> String {
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..end]).into_owned()
}

pub fn pad_poll(index: i32) -> serde_json::Value {
    let (rtx, rrx) = mpsc::channel();
    if worker_tx().send(Cmd::PadPoll { index, reply: rtx }).is_err() {
        return serde_json::json!({ "count": 0, "name": "", "kind": "NONE", "buttons": 0, "lx": 0, "ly": 0, "rx": 0, "ry": 0, "lt": 0, "rt": 0 });
    }
    match rrx.recv().ok().and_then(|r| r.ok()) {
        Some(st) => serde_json::json!({
            "count": st.count,
            "active_index": st.active_index,
            "name": cbuf_to_string(&st.name),
            "kind": cbuf_to_string(&st.kind),
            "buttons": st.buttons,
            "lx": st.lx,
            "ly": st.ly,
            "rx": st.rx,
            "ry": st.ry,
            "lt": st.lt,
            "rt": st.rt,
        }),
        None => serde_json::json!({ "count": 0, "name": "", "kind": "NONE", "buttons": 0, "lx": 0, "ly": 0, "rx": 0, "ry": 0, "lt": 0, "rt": 0 }),
    }
}

pub fn pad_list() -> serde_json::Value {
    let (rtx, rrx) = mpsc::channel();
    if worker_tx().send(Cmd::PadList { reply: rtx }).is_err() {
        return serde_json::json!([]);
    }
    match rrx.recv().ok().and_then(|r| r.ok()) {
        Some(raw) => serde_json::from_str(&raw).unwrap_or_else(|_| serde_json::json!([])),
        None => serde_json::json!([]),
    }
}

fn parse_c_json(buf: &[u8]) -> serde_json::Value {
    let s = cbuf_to_string(buf);
    serde_json::from_str(&s).unwrap_or_else(|_| serde_json::json!({ "ok": false, "error": "invalid RA response" }))
}

pub fn ra_login(username: String, password: Option<String>, token: Option<String>) -> serde_json::Value {
    let Ok(api) = ra_api() else {
        return serde_json::json!({ "ok": false, "error": "RetroAchievements engine unavailable" });
    };
    let c_u = CString::new(username).unwrap_or_default();
    let c_p = CString::new(password.unwrap_or_default()).unwrap_or_default();
    let c_t = CString::new(token.unwrap_or_default()).unwrap_or_default();
    let mut buf = vec![0u8; 4096];
    unsafe { (api.login)(c_u.as_ptr(), c_p.as_ptr(), c_t.as_ptr(), buf.as_mut_ptr() as *mut c_char, buf.len() as c_int) };
    parse_c_json(&buf)
}

pub fn ra_logout() -> serde_json::Value {
    if let Ok(api) = ra_api() {
        unsafe { (api.logout)() };
    }
    serde_json::json!({ "ok": true })
}

pub fn ra_set_options(hardcore: bool, encore: bool) -> serde_json::Value {
    if let Ok(api) = ra_api() {
        unsafe { (api.set_options)(if hardcore { 1 } else { 0 }, if encore { 1 } else { 0 }) };
    }
    serde_json::json!({ "ok": true })
}

pub fn ra_load_game(sys: String, path: String, use_ext_ram: bool) -> serde_json::Value {
    let Ok(api) = ra_api() else {
        return serde_json::json!({ "ok": false, "loaded": false, "error": "RetroAchievements engine unavailable" });
    };
    let c_s = CString::new(sys).unwrap_or_default();
    let c_p = CString::new(path).unwrap_or_default();
    let mut buf = vec![0u8; 8192];
    unsafe {
        (api.load_game)(
            c_s.as_ptr(),
            c_p.as_ptr(),
            if use_ext_ram { 1 } else { 0 },
            buf.as_mut_ptr() as *mut c_char,
            buf.len() as c_int,
        )
    };
    parse_c_json(&buf)
}

pub fn ra_unload_game() -> serde_json::Value {
    if let Ok(api) = ra_api() {
        unsafe { (api.unload_game)() };
    }
    serde_json::json!({ "ok": true })
}

pub fn ra_poll_state() -> serde_json::Value {
    let Ok(api) = ra_api() else {
        return serde_json::json!({ "logged_in": false, "game_loaded": false, "events": [] });
    };
    let mut buf = vec![0u8; 16384];
    unsafe { (api.poll_state)(buf.as_mut_ptr() as *mut c_char, buf.len() as c_int) };
    parse_c_json(&buf)
}

pub fn ra_get_achievements() -> serde_json::Value {
    let Ok(api) = ra_api() else {
        return serde_json::json!([]);
    };
    let mut buf = vec![0u8; 262144];
    unsafe { (api.get_achievements)(buf.as_mut_ptr() as *mut c_char, buf.len() as c_int) };
    let s = cbuf_to_string(&buf);
    serde_json::from_str(&s).unwrap_or_else(|_| serde_json::json!([]))
}
