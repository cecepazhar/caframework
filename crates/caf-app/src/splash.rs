//! Splash screen desktop: jendela kecil terpisah, tanpa bingkai dan transparan, dengan kartu
//! bersudut bulat (lihat `frontend/static/splash.html`). Jendela utama dibuat tersembunyi;
//! begitu frontend melapor siap (`splash_ready`) dan splash sudah tampil minimal
//! `SPLASH.min_ms`, jendela utama tampil (maximized bila diatur) dan splash ditutup.
//! Paling lama `SPLASH.max_ms` sejak splash terlihat, jendela utama tetap ditampilkan walau
//! frontend belum siap. Overlay di dalam halaman (`app.html`) menutupi sisa waktunya.
//!
//! Konfigurasi: `[splash]` di app.toml -> `caf_core::generated::splash::SPLASH`.
//! Android tidak punya jendela kedua; di sana kartu yang sama tampil sebagai overlay halaman.

use caf_core::generated::splash::SPLASH;

/// Ruang transparan di sekeliling kartu untuk bayangan CSS (px, per sisi).
const SHADOW_PAD: u32 = 28;

/// Query string untuk splash.html. Nilai di-encode supaya aman di URL.
pub fn query(app: &tauri::AppHandle, mode: &str) -> String {
    let info = app.package_info();
    let brand = &caf_core::generated::brand::BRAND;
    let by = match (brand.developer, brand.company) {
        (d, "") => d.to_string(),
        (d, c) => format!("{d} · {c}"),
    };
    let pairs = [
        ("name", info.name.clone()),
        ("version", info.version.to_string()),
        ("tagline", SPLASH.tagline.to_string()),
        ("brand", SPLASH.brand.to_string()),
        ("by", by),
        ("radius", SPLASH.radius.to_string()),
        ("pad", SHADOW_PAD.to_string()),
        ("mode", mode.to_string()),
    ];
    pairs
        .iter()
        .map(|(k, v)| format!("{k}={}", encode(v)))
        .collect::<Vec<_>>()
        .join("&")
}

fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(desktop)]
mod imp {
    use super::{SHADOW_PAD, SPLASH, query};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};
    use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

    pub const LABEL: &str = "splash";

    #[derive(Default)]
    pub struct SplashState {
        created_at: Mutex<Option<Instant>>,
        shown_at: Mutex<Option<Instant>>,
        ready: AtomicBool,
        finished: AtomicBool,
    }

    impl SplashState {
        fn since_visible(&self) -> Duration {
            let at = self
                .shown_at
                .lock()
                .ok()
                .and_then(|g| *g)
                .or_else(|| self.created_at.lock().ok().and_then(|g| *g));
            at.map(|t| t.elapsed()).unwrap_or_default()
        }
    }

    /// Membuat jendela splash (tersembunyi sampai halamannya selesai dimuat) dan memulai
    /// pengatur waktu min/max. Mengembalikan `false` bila splash dimatikan atau gagal dibuat;
    /// pemanggil lalu menampilkan jendela utama seperti biasa.
    pub fn create(app: &tauri::App) -> bool {
        if !SPLASH.enabled {
            return false;
        }
        let handle = app.handle().clone();
        app.manage(SplashState::default());

        let url = WebviewUrl::App(format!("splash.html?{}", query(&handle, "window")).into());
        let w = f64::from(SPLASH.width + SHADOW_PAD * 2);
        let h = f64::from(SPLASH.height + SHADOW_PAD * 2);
        let mut builder = WebviewWindowBuilder::new(&handle, LABEL, url);
        if let Some(args) = crate::window::browser_args(app) {
            builder = builder.additional_browser_args(&args);
        }
        let built = builder
            .title(handle.package_info().name.clone())
            .inner_size(w, h)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .center()
            .visible(false)
            .build();
        if let Err(e) = built {
            eprintln!("splash: gagal membuat jendela splash: {e}");
            return false;
        }
        if let Ok(mut g) = handle.state::<SplashState>().created_at.lock() {
            *g = Some(Instant::now());
        }

        // Pengatur waktu: selesai saat (siap && >= min) atau (>= max).
        let timer = handle.clone();
        tauri::async_runtime::spawn(async move {
            let min = Duration::from_millis(SPLASH.min_ms);
            let max = Duration::from_millis(SPLASH.max_ms);
            // Jaring pengaman bila event page-load splash tidak pernah datang.
            let mut forced_show = false;
            loop {
                tokio::time::sleep(Duration::from_millis(50)).await;
                let st = timer.state::<SplashState>();
                if st.finished.load(Ordering::SeqCst) {
                    break;
                }
                let since = st.since_visible();
                if !forced_show
                    && st.shown_at.lock().map(|g| g.is_none()).unwrap_or(false)
                    && since > Duration::from_millis(1500)
                {
                    forced_show = true;
                    page_loaded(&timer);
                }
                if (st.ready.load(Ordering::SeqCst) && since >= min) || since >= max {
                    finish(&timer);
                    break;
                }
            }
        });
        true
    }

    /// Dipanggil dari `on_page_load` saat splash.html selesai dimuat: tampilkan splash.
    pub fn page_loaded(app: &AppHandle) {
        let Some(win) = app.get_webview_window(LABEL) else {
            return;
        };
        let st = app.state::<SplashState>();
        if let Ok(mut g) = st.shown_at.lock() {
            if g.is_some() {
                return;
            }
            *g = Some(Instant::now());
        }
        let _ = win.show();
    }

    /// Frontend jendela utama sudah siap dipakai.
    pub fn ready(app: &AppHandle) {
        if let Some(st) = app.try_state::<SplashState>() {
            st.ready.store(true, Ordering::SeqCst);
        } else {
            show_main(app);
        }
    }

    /// Teruskan langkah boot ke kartu splash ("Memuat font…", 75).
    pub fn step(app: &AppHandle, text: &str, pct: Option<f64>) {
        let Some(win) = app.get_webview_window(LABEL) else {
            return;
        };
        let text = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into());
        let pct = pct.map_or("null".to_string(), |p| p.clamp(0.0, 100.0).to_string());
        let _ = win.eval(format!(
            "window.cafSplash && window.cafSplash.step({text}, {pct});"
        ));
    }

    fn show_main(app: &AppHandle) {
        if let Some(main) = app.get_webview_window("main") {
            if SPLASH.maximize_main {
                let _ = main.maximize();
            }
            let _ = main.show();
            let _ = main.set_focus();
        }
    }

    fn finish(app: &AppHandle) {
        let st = app.state::<SplashState>();
        if st.finished.swap(true, Ordering::SeqCst) {
            return;
        }
        println!(
            "CAFRAMEWORK_SPLASH_MS={} ready={}",
            st.since_visible().as_millis(),
            st.ready.load(Ordering::SeqCst)
        );
        show_main(app);
        if let Some(win) = app.get_webview_window(LABEL) {
            let _ = win.eval("window.cafSplash && window.cafSplash.done();");
            let win2 = win.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(260)).await;
                let _ = win2.close();
            });
        }
    }
}

#[cfg(desktop)]
pub use imp::{LABEL, create, page_loaded, ready, step};

#[cfg(not(desktop))]
pub const LABEL: &str = "splash";
#[cfg(not(desktop))]
pub fn create(_app: &tauri::App) -> bool {
    false
}
#[cfg(not(desktop))]
pub fn page_loaded(_app: &tauri::AppHandle) {}
#[cfg(not(desktop))]
pub fn ready(_app: &tauri::AppHandle) {}
#[cfg(not(desktop))]
pub fn step(_app: &tauri::AppHandle, _text: &str, _pct: Option<f64>) {}

/// Skrip yang disuntikkan ke jendela utama sebelum halaman dimuat, agar `app.html` tahu
/// splash berjalan di jendela terpisah (desktop) dan memakai batas waktu dari app.toml.
pub fn init_script(app: &tauri::AppHandle, window_mode: bool) -> String {
    let mode = if window_mode { "window" } else { "overlay" };
    format!(
        "window.__CAF_SPLASH__={{mode:{:?},minMs:{},maxMs:{},enabled:{},width:{},height:{},query:{:?}}};",
        mode,
        SPLASH.min_ms,
        SPLASH.max_ms,
        SPLASH.enabled,
        SPLASH.width + SHADOW_PAD * 2,
        SPLASH.height + SHADOW_PAD * 2,
        query(app, "overlay")
    )
}
