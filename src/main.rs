// Logit Browser 2.0 — versión CEF 158.
// UI oscura minimalista con identidad propia, inspirada en Helium, y
// config local en %APPDATA%\LogitBrowser. Ventana y contenido en estilo
// Alloy: las vistas Chrome nunca creaban su browser (ej. 19-23) y la
// prioridad es que navegue de verdad. uBlock Origin Lite se carga con
// --load-extension y su estado se ve en la página propia de extensiones.
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use cef::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const TOOLBAR: &str = include_str!("toolbar.html");
const START: &str = include_str!("start.html");
const SETTINGS: &str = include_str!("settings.html");
const LIST: &str = include_str!("list.html");
const WELCOME: &str = include_str!("welcome.html");

// ---------------------------------------------------------------- config
#[derive(Clone)]
struct Config {
    tema: String,
    acento: String,
    buscador: String,
    inicio: String,
    compacto: bool,
    interfaz: String,
    btn_inicio: bool,
    btn_estrella: bool,
    restaurar: bool,
    bmbar: bool,
    bienvenida: bool,
    ublock: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            tema: "oscuro".into(),
            acento: "#35d0ba".into(),
            buscador: "duckduckgo".into(),
            inicio: String::new(),
            compacto: false,
            interfaz: "normal".into(),
            btn_inicio: true,
            btn_estrella: true,
            restaurar: true,
            bmbar: true,
            bienvenida: false,
            ublock: true,
        }
    }
}
impl Config {
    fn colors(&self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self.tema.as_str() {
            "negro" => ("#000000", "#0d0d10", "#f2f2f2", "#8b8b93"),
            "claro" => ("#eef0f3", "#ffffff", "#1c1e21", "#6b7078"),
            _ => ("#101318", "#1b1f27", "#eef1f4", "#98a2ad"),
        }
    }
    fn search_url(&self, q: &str) -> String {
        let q = urlencode(q);
        match self.buscador.as_str() {
            "google" => format!("https://www.google.com/search?q={q}"),
            "bing" => format!("https://www.bing.com/search?q={q}"),
            "brave" => format!("https://search.brave.com/search?q={q}"),
            "startpage" => format!("https://www.startpage.com/sp/search?query={q}"),
            _ => format!("https://duckduckgo.com/?q={q}"),
        }
    }
    fn engine_name(&self) -> &'static str {
        match self.buscador.as_str() {
            "google" => "Google",
            "bing" => "Bing",
            "brave" => "Brave",
            "startpage" => "Startpage",
            _ => "DuckDuckGo",
        }
    }
    fn toolbar_h(&self) -> i32 {
        let base = if self.compacto { 64 } else { 82 };
        base + match self.interfaz.as_str() {
            "pequena" => -8,
            "grande" => 10,
            _ => 0,
        }
    }
}

fn data_dir() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var("APPDATA").unwrap_or_else(|_| ".".into())
    } else {
        std::env::var("HOME").unwrap_or_else(|_| ".".into())
    };
    let dir = PathBuf::from(base).join("LogitBrowser");
    let _ = std::fs::create_dir_all(&dir);
    dir
}
/// Log de arranque en %APPDATA%\LogitBrowser\logitbrowser.log. Solo unas
/// líneas por arranque: sirve para diagnosticar si la ventana no aparece.
fn log_line(msg: &str) {
    use std::io::Write;
    let path = data_dir().join("logitbrowser.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(f, "[{secs}] {msg}");
    }
}
fn apply(c: &mut Config, k: &str, v: &str) {
    match k {
        "tema" => c.tema = v.into(),
        "acento" if v.starts_with('#') && v.len() == 7 => c.acento = v.into(),
        "buscador" => c.buscador = v.into(),
        "inicio" => c.inicio = v.into(),
        "compacto" => c.compacto = v == "1",
        "interfaz" => c.interfaz = v.into(),
        "btn_inicio" => c.btn_inicio = v == "1",
        "btn_estrella" => c.btn_estrella = v == "1",
        "restaurar" => c.restaurar = v == "1",
        "bmbar" => c.bmbar = v == "1",
        "bienvenida" => c.bienvenida = v == "1",
        "ublock" => c.ublock = v == "1",
        _ => {}
    }
}
fn load_config() -> Config {
    let mut c = Config::default();
    if let Ok(txt) = std::fs::read_to_string(data_dir().join("config.txt")) {
        for line in txt.lines() {
            if let Some((k, v)) = line.split_once('=') {
                apply(&mut c, k.trim(), v.trim());
            }
        }
    }
    c
}
fn save_config(c: &Config) {
    let txt = format!(
        "tema={}\nacento={}\nbuscador={}\ninicio={}\ncompacto={}\ninterfaz={}\nbtn_inicio={}\nbtn_estrella={}\nrestaurar={}\ndormir=1\nbmbar={}\nbienvenida={}\nublock={}\n",
        c.tema, c.acento, c.buscador, c.inicio, c.compacto as u8, c.interfaz,
        c.btn_inicio as u8, c.btn_estrella as u8, c.restaurar as u8, c.bmbar as u8,
        c.bienvenida as u8, c.ublock as u8
    );
    let _ = std::fs::write(data_dir().join("config.txt"), txt);
}
fn load_pairs(file: &str) -> Vec<(String, String)> {
    std::fs::read_to_string(data_dir().join(file))
        .map(|t| {
            t.lines()
                .filter_map(|l| l.split_once('|'))
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect()
        })
        .unwrap_or_default()
}
fn save_pairs(file: &str, v: &[(String, String)]) {
    let txt: Vec<String> = v.iter().map(|(t, u)| format!("{t}|{u}")).collect();
    let _ = std::fs::write(data_dir().join(file), txt.join("\n"));
}
fn urlencode(s: &str) -> String {
    let mut out = String::new();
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
fn urldecode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "")
        .replace('<', "\\u003c")
}
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}
fn themed(html: &str, c: &Config) -> String {
    let (bg, panel, text, muted) = c.colors();
    html.replace("__BG__", bg)
        .replace("__PANEL__", panel)
        .replace("__TEXT__", text)
        .replace("__MUTED__", muted)
        .replace("__ACCENT__", &c.acento)
        .replace("__TABH__", if c.compacto { "30" } else { "36" })
        .replace("__SHOWHOME__", if c.btn_inicio { "" } else { "display:none" })
        .replace("__SHOWSTAR__", if c.btn_estrella { "" } else { "display:none" })
        .replace(
            "__FS__",
            match c.interfaz.as_str() {
                "pequena" => "12",
                "grande" => "15",
                _ => "13.5",
            },
        )
}
fn data_uri(html: &str) -> String {
    format!("data:text/html;charset=utf-8,{}", urlencode(html))
}
fn favicon_for(url: &str) -> String {
    if let Some(rest) = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")) {
        let host = rest.split('/').next().unwrap_or("");
        if !host.is_empty() {
            let scheme = if url.starts_with("https") { "https" } else { "http" };
            return format!("{scheme}://{host}/favicon.ico");
        }
    }
    String::new()
}

// ---------------------------------------------------------------- estado
struct Tab {
    id: u64,
    view: Option<BrowserView>,
    browser: Option<Browser>,
    url: String, // logit:start | logit:settings | logit:history | ... | https://…
    title: String,
    loading: bool,
    incognito: bool,
    favicon: String,
    zoom: f64,
    pending_url: Option<String>, // navegación pedida antes de que exista el browser
}
struct State {
    cfg: Config,
    bookmarks: Vec<(String, String)>,
    history: Vec<(String, String)>,   // (título, url), reciente primero
    downloads: Vec<(String, String)>, // (nombre, ruta)
    tabs: Vec<Tab>,
    active: usize,
    closed: Vec<String>,
    window: Option<Window>,
    toolbar_view: Option<BrowserView>,
    toolbar_browser: Option<Browser>,
    overlay: i32,
    downloading: i32,
    browsers_open: i32,
    next_tab_id: u64,
    closing: bool,
    selftest: bool,
    shown: Option<usize>, // pestaña cuya vista ya está en la ventana
}
type Shared = Arc<Mutex<State>>;

impl State {
    fn new() -> Self {
        Self {
            cfg: load_config(),
            bookmarks: load_pairs("marcadores.txt"),
            history: load_pairs("historial.txt"),
            downloads: load_pairs("descargas.txt"),
            tabs: Vec::new(),
            active: 0,
            closed: Vec::new(),
            window: None,
            toolbar_view: None,
            toolbar_browser: None,
            overlay: 0,
            downloading: 0,
            browsers_open: 0,
            next_tab_id: 1,
            closing: false,
            selftest: std::env::args().any(|a| a == "--logit-selftest"),
            shown: None,
        }
    }
    fn home_url(&self) -> String {
        if self.cfg.inicio.trim().is_empty() {
            "logit:start".into()
        } else {
            self.normalize(&self.cfg.inicio.clone())
        }
    }
    fn normalize(&self, input: &str) -> String {
        let s = input.trim();
        if s.is_empty() {
            return "logit:start".into();
        }
        if s.starts_with("http://")
            || s.starts_with("https://")
            || s.starts_with("chrome://")
            || s.starts_with("about:")
            || s.starts_with("logit:")
        {
            return s.into();
        }
        if !s.contains(char::is_whitespace) && (s.contains('.') || s.starts_with("localhost")) {
            return format!("https://{s}");
        }
        self.cfg.search_url(s)
    }
    fn start_html(&self) -> String {
        let chips: String = self
            .bookmarks
            .iter()
            .map(|(t, u)| {
                format!(
                    "<button class=\"chip\" data-url=\"{}\">{}</button>",
                    html_escape(u),
                    html_escape(t)
                )
            })
            .collect();
        themed(START, &self.cfg)
            .replace("__ENGINE__", self.cfg.engine_name())
            .replace("__BOOKMARKS__", &chips)
    }
    fn settings_html(&self) -> String {
        let c = &self.cfg;
        let values = format!(
            "{{\"tema\":\"{}\",\"acento\":\"{}\",\"buscador\":\"{}\",\"inicio\":\"{}\",\"compacto\":\"{}\",\"interfaz\":\"{}\",\"btn_inicio\":\"{}\",\"btn_estrella\":\"{}\",\"bmbar\":\"{}\",\"restaurar\":\"{}\",\"ublock\":\"{}\"}}",
            json_escape(&c.tema), json_escape(&c.acento), json_escape(&c.buscador),
            json_escape(&c.inicio), c.compacto as u8, json_escape(&c.interfaz),
            c.btn_inicio as u8, c.btn_estrella as u8, c.bmbar as u8, c.restaurar as u8, c.ublock as u8
        );
        themed(SETTINGS, c).replace("__VALUES__", &values)
    }
    fn welcome_html(&self) -> String {
        let c = &self.cfg;
        let values = format!(
            "{{\"tema\":\"{}\",\"acento\":\"{}\",\"buscador\":\"{}\",\"ublock\":\"{}\"}}",
            json_escape(&c.tema), json_escape(&c.acento),
            json_escape(&c.buscador), c.ublock as u8
        );
        themed(WELCOME, c).replace("__VALUES__", &values)
    }
    fn list_html(&self, kind: &str) -> String {
        let (title, items, actions): (&str, String, String) = match kind {
            "history" => (
                "Historial",
                self.history
                    .iter()
                    .take(200)
                    .map(|(t, u)| item_html(t, u, ""))
                    .collect(),
                "<button onclick=\"send('clearhistory')\">Borrar historial</button>".into(),
            ),
            "downloads" => (
                "Descargas",
                self.downloads
                    .iter()
                    .take(100)
                    .map(|(n, p)| item_html(n, p, ""))
                    .collect(),
                "<button class=\"plain\" onclick=\"send('opendownloads')\">Abrir carpeta Descargas</button>".into(),
            ),
            "extensions" => (
                "Extensiones",
                format!(
                    "<div class=\"item\"><div class=\"tx\"><div class=\"t\">uBlock Origin Lite</div><div class=\"u\">{}</div></div><div class=\"when\">{}</div></div><div class=\"item\"><div class=\"tx\"><div class=\"t\">Carpeta de extensiones propias</div><div class=\"u\">{}</div></div></div>",
                    if self.cfg.ublock { "Bloquea anuncios y rastreadores. Se carga al abrir el navegador." } else { "Desactivado en Ajustes. El cambio se aplica al reiniciar." },
                    if self.cfg.ublock { "Activado" } else { "Apagado" },
                    html_escape(&data_dir().join("extensiones").to_string_lossy())
                ),
                "<button class=\"plain\" onclick=\"send('extfolder')\">Abrir carpeta de extensiones</button>".into(),
            ),
            _ => (
                "Marcadores",
                self.bookmarks
                    .iter()
                    .map(|(t, u)| item_html(t, u, ""))
                    .collect(),
                String::new(),
            ),
        };
        let items = if items.is_empty() {
            "<div class=\"empty\">Nada por aquí todavía.</div>".to_string()
        } else {
            items
        };
        themed(LIST, &self.cfg)
            .replace("__TITLE__", title)
            .replace("__ITEMS__", &items)
            .replace("__ACTIONS__", &actions)
    }
    /// URL real que carga CEF para una URL lógica de pestaña.
    fn real_url(&self, url: &str) -> String {
        match url {
            "logit:start" => data_uri(&self.start_html()),
            "logit:settings" => data_uri(&self.settings_html()),
            "logit:history" => data_uri(&self.list_html("history")),
            "logit:downloads" => data_uri(&self.list_html("downloads")),
            "logit:bookmarks" => data_uri(&self.list_html("bookmarks")),
            "logit:welcome" => data_uri(&self.welcome_html()),
            "logit:extensions" => data_uri(&self.list_html("extensions")),
            other => other.to_string(),
        }
    }
    fn save_session(&self) {
        if !self.cfg.restaurar {
            let _ = std::fs::remove_file(data_dir().join("sesion.txt"));
            return;
        }
        let urls: Vec<&str> = self
            .tabs
            .iter()
            .filter(|t| !t.incognito && !t.url.starts_with("logit:"))
            .map(|t| t.url.as_str())
            .collect();
        let _ = std::fs::write(data_dir().join("sesion.txt"), urls.join("\n"));
    }
    fn add_history(&mut self, title: &str, url: &str) {
        if !url.starts_with("http") {
            return;
        }
        self.history.retain(|(_, u)| u != url);
        self.history.insert(
            0,
            (
                if title.is_empty() { url.to_string() } else { title.to_string() },
                url.to_string(),
            ),
        );
        self.history.truncate(500);
        save_pairs("historial.txt", &self.history);
    }
    /// Construye el estado para la barra SIN llamar a CEF: seguro con el
    /// lock tomado. Devuelve (js, browser de la barra, ventana, título).
    fn state_payload(&self) -> Option<(String, Option<Browser>, Option<Window>, String)> {
        let tabs: Vec<String> = self
            .tabs
            .iter()
            .map(|t| {
                format!(
                    "{{\"title\":\"{}\",\"sleep\":{},\"incognito\":{},\"favicon\":\"{}\"}}",
                    json_escape(&t.title),
                    t.view.is_none(),
                    t.incognito,
                    json_escape(&t.favicon)
                )
            })
            .collect();
        let cur = self.tabs.get(self.active)?;
        let shown = if cur.url.starts_with("logit:") || cur.url.starts_with("data:") {
            String::new()
        } else {
            cur.url.clone()
        };
        let bookmarked = self.bookmarks.iter().any(|(_, u)| u == &cur.url);
        let bms: Vec<String> = self
            .bookmarks
            .iter()
            .take(30)
            .map(|(t, u)| {
                format!(
                    "{{\"t\":\"{}\",\"u\":\"{}\"}}",
                    json_escape(t),
                    json_escape(u)
                )
            })
            .collect();
        let zoom_pct = (100.0 * 1.2f64.powf(cur.zoom)).round() as i32;
        let js = format!(
            "window.__setState&&window.__setState({{\"tabs\":[{}],\"active\":{},\"url\":\"{}\",\"loading\":{},\"bookmarked\":{},\"downloading\":{},\"zoom\":{},\"bmbar\":{},\"bookmarks\":[{}]}})",
            tabs.join(","), self.active, json_escape(&shown), cur.loading, bookmarked,
            self.downloading > 0, zoom_pct, self.cfg.bmbar, bms.join(",")
        );
        let title = if cur.title.is_empty() {
            "Logit Browser".to_string()
        } else {
            format!("{} — Logit Browser", cur.title)
        };
        Some((js, self.toolbar_browser.clone(), self.window.clone(), title))
    }
}
/// Empuja el estado a la barra y el título a la ventana. NUNCA retener el
/// lock al llamar a CEF: esas llamadas pueden disparar callbacks síncronos
/// (preferred_size, on_title_change...) que intentan tomar el mismo Mutex
/// en el mismo hilo y cuelgan la UI (ventana blanca «No responde», v2.0.5).
fn push_state(shared: &Shared) {
    let payload = { shared.lock().unwrap().state_payload() };
    let Some((js, toolbar, window, title)) = payload else { return };
    if let Some(b) = toolbar {
        if let Some(frame) = b.main_frame() {
            frame.execute_java_script(
                Some(&CefString::from(js.as_str())),
                Some(&CefString::from("logit://toolbar")),
                0,
            );
        }
    }
    if let Some(w) = window {
        w.set_title(Some(&CefString::from(title.as_str())));
    }
}
fn item_html(t: &str, u: &str, when: &str) -> String {
    let fav = favicon_for(u);
    let img = if fav.is_empty() {
        String::new()
    } else {
        format!("<img src=\"{}\" onerror=\"this.remove()\">", html_escape(&fav))
    };
    format!(
        "<div class=\"item\" data-url=\"{}\">{}<div class=\"tx\"><div class=\"t\">{}</div><div class=\"u\">{}</div></div><div class=\"when\">{}</div></div>",
        html_escape(u), img, html_escape(t), html_escape(u), html_escape(when)
    )
}

// ------------------------------------------------------------- vistas
fn make_view(
    shared: &Shared,
    url: &str,
    style: RuntimeStyle,
    incognito: bool,
    is_toolbar: bool,
    tab_id: u64,
) -> Option<BrowserView> {
    let mut client = LogitClient::new(shared.clone(), is_toolbar, tab_id);
    let mut delegate = LogitBrowserViewDelegate::new(shared.clone(), style, is_toolbar);
    let settings = BrowserSettings {
        background_color: 0xFF14161A,
        ..Default::default()
    };
    let url_txt = url.to_string();
    let url = CefString::from(url);
    let view = if incognito {
        // Contexto en memoria: sin cookies ni historial en disco.
        let ctx_settings = RequestContextSettings::default();
        let mut ctx = request_context_create_context(Some(&ctx_settings), None);
        browser_view_create(
            Some(&mut client),
            Some(&url),
            Some(&settings),
            None,
            ctx.as_mut(),
            Some(&mut delegate),
        )
    } else {
        browser_view_create(
            Some(&mut client),
            Some(&url),
            Some(&settings),
            None,
            None,
            Some(&mut delegate),
        )
    };
    log_line(&format!(
        "make_view toolbar={is_toolbar} chrome={} view={} browser_inmediato={} url={}",
        style == RuntimeStyle::CHROME,
        view.is_some(),
        view.as_ref().map(|v| v.browser().is_some()).unwrap_or(false),
        if url_txt.starts_with("data:") { format!("data:({} bytes)", url_txt.len()) } else { url_txt.chars().take(80).collect() }
    ));
    view
}

fn set_flex(window: &Window, view: &BrowserView, flex: i32) {
    if let Some(layout) = window.get_layout().and_then(|l| l.as_box_layout()) {
        let mut v = View::from(view);
        layout.set_flex_for_view(Some(&mut v), flex);
    }
}

fn ensure_tab_view(shared: &Shared, idx: usize) {
    let (url, incognito, has_view, tab_id) = {
        let st = shared.lock().unwrap();
        let t = &st.tabs[idx];
        (st.real_url(&t.url), t.incognito, t.view.is_some(), t.id)
    };
    if has_view {
        return;
    }
    // Contenido Alloy: crea browser y carga (como la barra). Las vistas
    // Chrome nunca lo creaban pese a ventana Chrome y una sola vista.
    let view = make_view(shared, &url, RuntimeStyle::ALLOY, incognito, false, tab_id);
    if let Some(view) = view {
        shared.lock().unwrap().tabs[idx].view = Some(view);
    }
}

fn show_active(shared: &Shared) {
    let active = shared.lock().unwrap().active;
    if shared.lock().unwrap().shown != Some(active) {
        // Una ventana Chrome admite COMO MÁXIMO una BrowserView Chrome
        // (docs cef_runtime_style_t): antes de crear la de la pestaña
        // activa hay que retirar y soltar la anterior, o CEF nunca crea
        // su browser. Las demás pestañas quedan dormidas sin vista.
        if let Some(window) = shared.lock().unwrap().window.clone() {
            while window.child_view_count() > 1 {
                if let Some(child) = window.child_view_at(1) {
                    let mut child = child;
                    window.remove_child_view(Some(&mut child));
                } else {
                    break;
                }
            }
        }
        // Recoger vistas/browsers de pestañas dormidas y soltarlos FUERA
        // del lock: soltarlos dentro dispara on_before_close en este
        // mismo hilo, que intenta tomar el Mutex -> deadlock (ej. 24,
        // cuelgue al pulsar nueva pestaña).
        let mut dropped_views = Vec::new();
        let mut dropped_browsers = Vec::new();
        {
            let mut st = shared.lock().unwrap();
            for (i, t) in st.tabs.iter_mut().enumerate() {
                if i != active {
                    if let Some(v) = t.view.take() {
                        dropped_views.push(v);
                    }
                    if let Some(b) = t.browser.take() {
                        dropped_browsers.push(b);
                    }
                }
            }
            st.shown = None;
        }
        drop(dropped_views);
        drop(dropped_browsers);
    }
    ensure_tab_view(shared, active);
    if shared.lock().unwrap().shown == Some(active) {
        // Ya está en la ventana: quitarla y re-añadirla puede cancelar la
        // creación del browser Chrome (v2.0.7: browser nunca aparecía).
        log_line(&format!("show_active: pestana={active} ya mostrada, sin re-anadir"));
        if let Some(w) = shared.lock().unwrap().window.clone() {
            w.layout();
        }
        ensure_browser(shared, active, 0);
        push_state(shared);
        return;
    }
    // Clonar handles y SOLTAR el lock antes de tocar CEF: add_child_view y
    // layout disparan preferred_size (que toma el lock) en el mismo hilo.
    let (window, view) = {
        let st = shared.lock().unwrap();
        let Some(window) = st.window.clone() else { return };
        (window, st.tabs.get(st.active).and_then(|t| t.view.clone()))
    };
    // Quita la vista de contenido anterior (la barra es el hijo 0).
    while window.child_view_count() > 1 {
        if let Some(child) = window.child_view_at(1) {
            let mut child = child;
            window.remove_child_view(Some(&mut child));
        } else {
            break;
        }
    }
    if let Some(view) = view {
        let mut v = View::from(&view);
        window.add_child_view(Some(&mut v));
        set_flex(&window, &view, 1);
        view.request_focus();
        shared.lock().unwrap().shown = Some(active);
        log_line(&format!(
            "show_active: pestana={active} anadida hijos={} browser={}",
            window.child_view_count(),
            view.browser().is_some()
        ));
    }
    window.layout();
    ensure_browser(shared, active, 0);
    push_state(shared);
}

/// Espera activa (sin bloquear la UI) a que la vista tenga browser real:
/// consulta view.browser() cada 500 ms hasta ~10 s. Al aparecer, oculta la
/// barra de Chrome, guarda el browser y aplica la URL pendiente si la hay.
/// No depende solo de on_after_created, que en Chrome runtime puede no
/// llegar a nuestro LifeSpanHandler para vistas de contenido.
fn ensure_browser(shared: &Shared, idx: usize, attempt: i32) {
    let (view, pending) = {
        let st = shared.lock().unwrap();
        match st.tabs.get(idx) {
            Some(t) => (t.view.clone(), t.pending_url.clone()),
            None => return,
        }
    };
    let stored = shared.lock().unwrap().tabs.get(idx).and_then(|t| t.browser.clone());
    let browser = stored.or_else(|| view.as_ref().and_then(|v| v.browser()));
    match browser {
        Some(b) => {
            if let Some(v) = &view {
                if let Some(tb) = v.chrome_toolbar() {
                    tb.set_visible(0); // barra propia, sin duplicar la de Chrome
                }
            }
            let (pending, old_browser) = {
                let mut st = shared.lock().unwrap();
                if idx < st.tabs.len() {
                    let old = std::mem::replace(&mut st.tabs[idx].browser, Some(b.clone()));
                    (st.tabs[idx].pending_url.take(), old)
                } else {
                    (None, None)
                }
            };
            drop(old_browser);
            log_line(&format!(
                "ensure_browser: pestana={idx} browser=si intento={attempt} pendiente={}",
                pending.is_some()
            ));
            if let Some(url) = pending {
                if let Some(frame) = b.main_frame() {
                    frame.load_url(Some(&CefString::from(url.as_str())));
                }
            }
        }
        None => {
            if attempt == 0 || attempt % 4 == 0 {
                log_line(&format!(
                    "ensure_browser: pestana={idx} browser=no intento={attempt} pendiente={}",
                    pending.is_some()
                ));
            }
            if attempt < 20 {
                let mut task = EnsureBrowserTask::new(shared.clone(), idx, attempt + 1);
                post_delayed_task(ThreadId::UI, Some(&mut task), 500);
            } else {
                log_line(&format!(
                    "ensure_browser: pestana={idx} SIN browser tras 10 s (vista en ventana pero CEF no lo crea)"
                ));
            }
        }
    }
}
fn add_tab(shared: &Shared, url: String, activate: bool, incognito: bool) {
    {
        let mut st = shared.lock().unwrap();
        let title = match url.as_str() {
            "logit:settings" => "Ajustes".into(),
            "logit:history" => "Historial".into(),
            "logit:downloads" => "Descargas".into(),
            "logit:bookmarks" => "Marcadores".into(),
            "logit:extensions" => "Extensiones".into(),
            "logit:welcome" => "Bienvenida".into(),
            u if u.starts_with("logit:") => "Nueva pestaña".into(),
            u => u.to_string(),
        };
        let id = st.next_tab_id;
        st.next_tab_id += 1;
        st.tabs.push(Tab {
            id,
            view: None,
            browser: None,
            favicon: favicon_for(&url),
            url,
            title,
            loading: false,
            incognito,
            zoom: 0.0,
            pending_url: None,
        });
        if activate {
            st.active = st.tabs.len() - 1;
        }
        st.save_session();
    }
    if activate {
        show_active(shared);
    } else {
        push_state(shared);
    }
}

fn switch_tab(shared: &Shared, idx: usize) {
    {
        let mut st = shared.lock().unwrap();
        if idx >= st.tabs.len() {
            return;
        }
        st.active = idx;
    }
    show_active(shared);
}

fn close_tab(shared: &Shared, idx: usize) {
    // Sacar la pestaña y soltar su vista/browser FUERA del lock (soltarlos
    // dentro puede disparar on_before_close -> deadlock, ej. 24).
    let (mut tab, empty) = {
        let mut st = shared.lock().unwrap();
        if idx >= st.tabs.len() {
            return;
        }
        let tab = st.tabs.remove(idx);
        st.shown = None;
        if !tab.url.starts_with("logit:") {
            st.closed.push(tab.url.clone());
        }
        if st.active >= st.tabs.len() && !st.tabs.is_empty() {
            st.active = st.tabs.len() - 1;
        } else if idx < st.active {
            st.active -= 1;
        }
        st.save_session();
        let empty = st.tabs.is_empty();
        (tab, empty)
    };
    let browser_to_close = tab.browser.take();
    let view_to_drop = tab.view.take();
    drop(tab);
    if empty {
        let home = shared.lock().unwrap().home_url();
        add_tab(shared, home, true, false);
    } else {
        show_active(shared);
    }
    if let Some(b) = browser_to_close {
        if let Some(host) = b.host() {
            host.close_browser(1);
        }
    }
    drop(view_to_drop);
}

fn navigate(shared: &Shared, idx: usize, url: &str) {
    ensure_tab_view(shared, idx);
    let real = {
        let mut st = shared.lock().unwrap();
        st.tabs[idx].url = url.to_string();
        st.tabs[idx].favicon = favicon_for(url);
        st.tabs[idx].loading = true;
        st.save_session();
        st.real_url(url)
    };
    let (browser, selftest) = {
        let st = shared.lock().unwrap();
        (
            st.tabs[idx]
                .browser
                .clone()
                .or_else(|| st.tabs[idx].view.as_ref().and_then(|v| v.browser())),
            st.selftest,
        )
    };
    if selftest {
        log_line(&format!("autoprueba: go destino={real} browser={}", browser.is_some()));
    }
    match browser {
        Some(b) => {
            if let Some(frame) = b.main_frame() {
                frame.load_url(Some(&CefString::from(real.as_str())));
            }
        }
        None => {
            // La vista existe pero CEF aún no creó su browser: guardar la
            // navegación y aplicarla en on_after_created (antes se perdía
            // en silencio y la pestaña se quedaba pensando).
            shared.lock().unwrap().tabs[idx].pending_url = Some(real);
            if shared.lock().unwrap().active == idx {
                show_active(shared); // ya mostrada: solo layout + reintento
            }
            ensure_browser(shared, idx, 0);
        }
    }
    push_state(shared);
}

fn active_browser(shared: &Shared) -> Option<Browser> {
    let st = shared.lock().unwrap();
    st.tabs.get(st.active).and_then(|t| {
        t.browser
            .clone()
            .or_else(|| t.view.as_ref().and_then(|v| v.browser()))
    })
}

fn reload_toolbar(shared: &Shared) {
    let (html, browser) = {
        let st = shared.lock().unwrap();
        (themed(TOOLBAR, &st.cfg), st.toolbar_browser.clone())
    };
    if let Some(b) = browser {
        if let Some(frame) = b.main_frame() {
            frame.load_url(Some(&CefString::from(data_uri(&html).as_str())));
        }
    }
    let window = shared.lock().unwrap().window.clone();
    if let Some(w) = window {
        w.layout();
    }
    push_state(shared);
}

fn downloads_dir() -> PathBuf {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("Downloads")
}
fn open_path(path: &PathBuf) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(path).spawn();
    #[cfg(not(windows))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}

// ------------------------------------------------------------- comandos
fn command(shared: &Shared, msg: &str) {
    match msg {
        "back" => {
            if let Some(b) = active_browser(shared) {
                b.go_back();
            }
        }
        "forward" => {
            if let Some(b) = active_browser(shared) {
                b.go_forward();
            }
        }
        "reload" | "key:ctrl+r" | "key:f5" => {
            if let Some(b) = active_browser(shared) {
                b.reload();
            }
        }
        "home" => {
            let (home, active) = {
                let st = shared.lock().unwrap();
                (st.home_url(), st.active)
            };
            navigate(shared, active, &home);
        }
        "newtab" | "key:ctrl+t" => add_tab(shared, "logit:start".into(), true, false),
        "key:ctrl+shift+n" => add_tab(shared, "logit:start".into(), true, true),
        "key:ctrl+w" => {
            let active = shared.lock().unwrap().active;
            close_tab(shared, active);
        }
        "key:ctrl+shift+t" => {
            let url = shared.lock().unwrap().closed.pop();
            if let Some(url) = url {
                add_tab(shared, url, true, false);
            }
        }
        "key:ctrl+tab" => {
            let (active, len) = {
                let st = shared.lock().unwrap();
                (st.active, st.tabs.len())
            };
            if len > 0 {
                switch_tab(shared, (active + 1) % len);
            }
        }
        "key:ctrl+l" => {
            let tb = shared.lock().unwrap().toolbar_browser.clone();
            if let Some(b) = tb {
                if let Some(f) = b.main_frame() {
                    f.execute_java_script(
                        Some(&CefString::from("window.focusAddress&&focusAddress()")),
                        Some(&CefString::from("logit://toolbar")),
                        0,
                    );
                }
            }
        }
        "key:ctrl+f" => {
            let tb = shared.lock().unwrap().toolbar_browser.clone();
            if let Some(b) = tb {
                if let Some(f) = b.main_frame() {
                    f.execute_java_script(
                        Some(&CefString::from("window.openFind&&openFind()")),
                        Some(&CefString::from("logit://toolbar")),
                        0,
                    );
                }
            }
        }
        "bookmark" | "key:ctrl+d" => {
            let mut st = shared.lock().unwrap();
            let (title, url) = {
                let t = &st.tabs[st.active];
                (t.title.clone(), t.url.clone())
            };
            if !url.starts_with("logit:") {
                if let Some(pos) = st.bookmarks.iter().position(|(_, u)| u == &url) {
                    st.bookmarks.remove(pos);
                } else {
                    st.bookmarks.push((title, url));
                }
                save_pairs("marcadores.txt", &st.bookmarks);
            }
            drop(st);
            push_state(shared);
        }
        "settings" | "history" | "downloads" | "bookmarks" => {
            let url = format!("logit:{msg}");
            let existing = shared
                .lock()
                .unwrap()
                .tabs
                .iter()
                .position(|t| t.url == url);
            match existing {
                Some(i) => {
                    switch_tab(shared, i);
                    navigate(shared, i, &url.clone());
                }
                None => add_tab(shared, url, true, false),
            }
        }
        "extensions" => add_tab(shared, "logit:extensions".into(), true, false),
        "welcome" => {
            let existing = shared.lock().unwrap().tabs.iter().position(|t| t.url == "logit:welcome");
            match existing {
                Some(i) => switch_tab(shared, i),
                None => add_tab(shared, "logit:welcome".into(), true, false),
            }
        }
        "defaultbrowser" => register_default_browser(),
        "webstore" => add_tab(
            shared,
            "https://chromewebstore.google.com/".into(),
            true,
            false,
        ),
        "extfolder" => {
            let dir = data_dir().join("extensiones");
            let _ = std::fs::create_dir_all(&dir);
            open_path(&dir);
        }
        "opendownloads" => open_path(&downloads_dir()),
        "clearhistory" => {
            let mut st = shared.lock().unwrap();
            st.history.clear();
            save_pairs("historial.txt", &st.history);
            drop(st);
            let active = shared.lock().unwrap().active;
            navigate(shared, active, "logit:history");
        }
        "wipe" => {
            {
                let mut st = shared.lock().unwrap();
                st.history.clear();
                save_pairs("historial.txt", &st.history);
            }
            let _ = std::fs::remove_file(data_dir().join("sesion.txt"));
            if let Some(b) = active_browser(shared) {
                if let Some(ctx) = b.host().and_then(|h| h.request_context()) {
                    ctx.clear_http_cache(None);
                }
            }
        }
        "print" | "key:ctrl+p" => {
            if let Some(host) = active_browser(shared).and_then(|b| b.host()) {
                host.print();
            }
        }
        "fullscreen" | "key:f11" => {
            let window = shared.lock().unwrap().window.clone();
            if let Some(w) = window {
                let fs = w.is_fullscreen();
                w.set_fullscreen(if fs == 0 { 1 } else { 0 });
            }
        }
        "findclear" => {
            if let Some(host) = active_browser(shared).and_then(|b| b.host()) {
                host.stop_finding(1);
            }
        }
        _ => {
            if let Some(rest) = msg.strip_prefix("go:") {
                let (url, active) = {
                    let st = shared.lock().unwrap();
                    (st.normalize(rest), st.active)
                };
                navigate(shared, active, &url);
            } else if let Some(rest) = msg.strip_prefix("switch:") {
                if let Ok(i) = rest.parse() {
                    switch_tab(shared, i);
                }
            } else if let Some(rest) = msg.strip_prefix("close:") {
                if let Ok(i) = rest.parse() {
                    close_tab(shared, i);
                }
            } else if let Some(rest) = msg.strip_prefix("move:") {
                let parts: Vec<&str> = rest.split(':').collect();
                if parts.len() == 2 {
                    if let (Ok(from), Ok(to)) =
                        (parts[0].parse::<usize>(), parts[1].parse::<usize>())
                    {
                        let mut st = shared.lock().unwrap();
                        if from < st.tabs.len() && to < st.tabs.len() && from != to {
                            let tab = st.tabs.remove(from);
                            st.tabs.insert(to, tab);
                            st.active = to;
                            st.save_session();
                            drop(st);
                            push_state(shared);
                        }
                    }
                }
            } else if let Some(rest) = msg.strip_prefix("duptab:") {
                if let Ok(i) = rest.parse::<usize>() {
                    let url = shared.lock().unwrap().tabs.get(i).map(|t| t.url.clone());
                    if let Some(url) = url {
                        add_tab(shared, url, true, false);
                    }
                }
            } else if let Some(rest) = msg.strip_prefix("reloadtab:") {
                if let Ok(i) = rest.parse::<usize>() {
                    switch_tab(shared, i);
                    command(shared, "reload");
                }
            } else if let Some(rest) = msg.strip_prefix("closeothers:") {
                if let Ok(keep) = rest.parse::<usize>() {
                    loop {
                        let len = shared.lock().unwrap().tabs.len();
                        if len <= 1 {
                            break;
                        }
                        close_tab(shared, if keep == 0 { 1 } else { 0 });
                        if keep > 0 {
                            // el índice guardado baja al cerrar anteriores
                        }
                    }
                }
            } else if let Some(rest) = msg.strip_prefix("overlay:") {
                if let Ok(px) = rest.parse::<i32>() {
                    let window = {
                        let mut st = shared.lock().unwrap();
                        st.overlay = px;
                        st.window.clone()
                    };
                    if let Some(w) = window {
                        w.layout();
                    }
                }
            } else if let Some(rest) = msg.strip_prefix("suggest:") {
                suggest(shared, rest);
            } else if let Some(rest) = msg.strip_prefix("find:") {
                if let Some((dir, q)) = rest.split_once(':') {
                    if let Some(host) = active_browser(shared).and_then(|b| b.host()) {
                        host.find(
                            Some(&CefString::from(q)),
                            if dir == "1" { 1 } else { 0 },
                            0,
                            1,
                        );
                    }
                }
            } else if let Some(rest) = msg.strip_prefix("zoom:") {
                let mut st = shared.lock().unwrap();
                let active = st.active;
                let z = &mut st.tabs[active].zoom;
                *z = match rest {
                    "+" => (*z + 0.5).min(5.0),
                    "-" => (*z - 0.5).max(-3.0),
                    _ => 0.0,
                };
                let level = *z;
                drop(st);
                if let Some(host) = active_browser(shared).and_then(|b| b.host()) {
                    host.set_zoom_level(level);
                }
                push_state(shared);
            } else if let Some(rest) = msg.strip_prefix("welcome-done:") {
                {
                    let mut st = shared.lock().unwrap();
                    for line in rest.lines() {
                        if let Some((k, v)) = line.split_once('=') {
                            apply(&mut st.cfg, k.trim(), v.trim());
                        }
                    }
                    st.cfg.bienvenida = true;
                    save_config(&st.cfg);
                }
                reload_toolbar(shared);
                let home = shared.lock().unwrap().home_url();
                let active = shared.lock().unwrap().active;
                navigate(shared, active, &home);
            } else if let Some(rest) = msg.strip_prefix("set:") {
                {
                    let mut st = shared.lock().unwrap();
                    for line in rest.lines() {
                        if let Some((k, v)) = line.split_once('=') {
                            apply(&mut st.cfg, k.trim(), v.trim());
                        }
                    }
                    save_config(&st.cfg);
                    st.save_session();
                }
                reload_toolbar(shared);
            }
        }
    }
}

fn suggest(shared: &Shared, text: &str) {
    let q = text.to_lowercase();
    let (items, tb) = {
        let st = shared.lock().unwrap();
        let mut seen: Vec<String> = Vec::new();
        let mut items: Vec<String> = Vec::new();
        for (t, u) in st.bookmarks.iter().chain(st.history.iter()) {
            if items.len() >= 6 {
                break;
            }
            if (t.to_lowercase().contains(&q) || u.to_lowercase().contains(&q))
                && !seen.contains(u)
            {
                seen.push(u.clone());
                items.push(format!(
                    "{{\"t\":\"{}\",\"u\":\"{}\"}}",
                    json_escape(t),
                    json_escape(u)
                ));
            }
        }
        (items, st.toolbar_browser.clone())
    };
    if let Some(b) = tb {
        if let Some(f) = b.main_frame() {
            let js = format!("window.__suggest&&__suggest([{}])", items.join(","));
            f.execute_java_script(
                Some(&CefString::from(js.as_str())),
                Some(&CefString::from("logit://toolbar")),
                0,
            );
        }
    }
}

// ------------------------------------------------------------- handlers
#[cfg(windows)]
type OsEvent = sys::MSG;
#[cfg(not(windows))]
type OsEvent = sys::XEvent;

fn tab_index_of(st: &State, browser: &Browser) -> Option<usize> {
    tab_index_of_id(st, browser, 0)
}

fn tab_index_of_id(st: &State, browser: &Browser, tab_id: u64) -> Option<usize> {
    if tab_id != 0 {
        if let Some(i) = st.tabs.iter().position(|t| t.id == tab_id) {
            return Some(i);
        }
    }
    let id = browser.identifier();
    // Asociación exacta por la vista: browsers internos de Chrome runtime
    // o de extensiones no deben robar la pestaña activa.
    st.tabs.iter().position(|t| {
        t.view
            .as_ref()
            .and_then(|v| v.browser())
            .map(|b| b.identifier())
            == Some(id)
            || t.browser.as_ref().map(|b| b.identifier()) == Some(id)
    })
}

wrap_client! {
    struct LogitClient {
        inner: Shared,
        is_toolbar: bool,
        tab_id: u64,
    }
    impl Client {
        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(LogitDisplayHandler::new(self.inner.clone(), self.is_toolbar, self.tab_id))
        }
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(LogitLifeSpanHandler::new(self.inner.clone(), self.is_toolbar, self.tab_id))
        }
        fn load_handler(&self) -> Option<LoadHandler> {
            Some(LogitLoadHandler::new(self.inner.clone(), self.is_toolbar, self.tab_id))
        }
        fn request_handler(&self) -> Option<RequestHandler> {
            Some(LogitRequestHandler::new(self.inner.clone(), self.is_toolbar, self.tab_id))
        }
        fn download_handler(&self) -> Option<DownloadHandler> {
            Some(LogitDownloadHandler::new(self.inner.clone()))
        }
        fn keyboard_handler(&self) -> Option<KeyboardHandler> {
            Some(LogitKeyboardHandler::new(self.inner.clone(), self.is_toolbar))
        }
    }
}

wrap_display_handler! {
    struct LogitDisplayHandler {
        inner: Shared,
        is_toolbar: bool,
        tab_id: u64,
    }
    impl DisplayHandler {
        fn on_title_change(&self, browser: Option<&mut Browser>, title: Option<&CefString>) {
            if self.is_toolbar {
                return;
            }
            let (Some(browser), Some(title)) = (browser, title) else { return };
            let title = title.to_string();
            let mut st = self.inner.lock().unwrap();
            if let Some(i) = tab_index_of_id(&st, browser, self.tab_id) {
                if !st.tabs[i].url.starts_with("logit:") && !title.trim().is_empty() {
                    st.tabs[i].title = title;
                    let (t, u, inc) = (
                        st.tabs[i].title.clone(),
                        st.tabs[i].url.clone(),
                        st.tabs[i].incognito,
                    );
                    if !inc {
                        st.add_history(&t, &u);
                    }
                }
            }
            drop(st);
            push_state(&self.inner);
        }
        fn on_address_change(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            if self.is_toolbar {
                return;
            }
            let (Some(browser), Some(frame), Some(url)) = (browser, frame, url) else {
                return;
            };
            if frame.is_main() == 0 {
                return;
            }
            let url = url.to_string();
            let mut st = self.inner.lock().unwrap();
            if let Some(i) = tab_index_of_id(&st, browser, self.tab_id) {
                if url.starts_with("http") || url.starts_with("chrome://") {
                    st.tabs[i].url = url.clone();
                    st.tabs[i].favicon = favicon_for(&url);
                    st.save_session();
                }
            }
            drop(st);
            push_state(&self.inner);
        }
        fn on_favicon_urlchange(
            &self,
            browser: Option<&mut Browser>,
            _icon_urls: Option<&mut CefStringList>,
        ) {
            if self.is_toolbar {
                return;
            }
            let Some(browser) = browser else { return };
            let mut st = self.inner.lock().unwrap();
            if let Some(i) = tab_index_of_id(&st, browser, self.tab_id) {
                let fav = favicon_for(&st.tabs[i].url.clone());
                if !fav.is_empty() {
                    st.tabs[i].favicon = fav;
                }
            }
            drop(st);
            push_state(&self.inner);
        }
    }
}

wrap_load_handler! {
    struct LogitLoadHandler {
        inner: Shared,
        is_toolbar: bool,
        tab_id: u64,
    }
    impl LoadHandler {
        fn on_loading_state_change(
            &self,
            browser: Option<&mut Browser>,
            is_loading: i32,
            _can_go_back: i32,
            _can_go_forward: i32,
        ) {
            let Some(browser) = browser else { return };
            let mut st = self.inner.lock().unwrap();
            if self.is_toolbar {
                let done = is_loading == 0;
                drop(st);
                if done {
                    push_state(&self.inner);
                }
                return;
            }
            if let Some(i) = tab_index_of_id(&st, browser, self.tab_id) {
                st.tabs[i].loading = is_loading != 0;
            }
            drop(st);
            push_state(&self.inner);
        }
        fn on_load_start(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, _transition_type: TransitionType) {
            if self.is_toolbar { return; }
            let Some(frame) = frame else { return };
            if frame.is_main() == 0 { return; }
            if self.inner.lock().unwrap().selftest {
                let url = CefString::from(&frame.url()).to_string();
                log_line(&format!("autoprueba: load_start {}", &url[..url.len().min(120)]));
            }
        }
        fn on_load_error(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, error_code: Errorcode, error_text: Option<&CefString>, failed_url: Option<&CefString>) {
            if self.is_toolbar { return; }
            let Some(frame) = frame else { return };
            if frame.is_main() == 0 { return; }
            if self.inner.lock().unwrap().selftest {
                log_line(&format!(
                    "autoprueba: load_error codigo={error_code:?} texto={} url={}",
                    error_text.map(|t| t.to_string()).unwrap_or_default(),
                    failed_url.map(|u| u.to_string()).unwrap_or_default()
                ));
            }
        }
        fn on_load_end(&self, browser: Option<&mut Browser>, frame: Option<&mut Frame>, http_status_code: i32) {
            if self.is_toolbar { return; }
            let (Some(_browser), Some(frame)) = (browser, frame) else { return };
            if frame.is_main() == 0 { return; }
            let url = CefString::from(&frame.url()).to_string();
            let st = self.inner.lock().unwrap();
            if st.selftest {
                let tabs = st.tabs.len();
                let welcome = st.tabs.iter().filter(|t| t.url == "logit:welcome").count();
                drop(st);
                log_line(&format!("autoprueba: load_end status={http_status_code} pestanas={tabs} bienvenidas={welcome} url={}", &url[..url.len().min(120)]));
                if url.starts_with("data:") {
                    log_line("autoprueba: carga local ok");
                }
                if url.contains("example.com") {
                    log_line(&format!("autoprueba: carga ok {url} pestanas={tabs} bienvenidas={welcome}"));
                }
            }
        }
    }
}

wrap_life_span_handler! {
    struct LogitLifeSpanHandler {
        inner: Shared,
        is_toolbar: bool,
        tab_id: u64,
    }
    impl LifeSpanHandler {
        fn on_before_popup(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _popup_id: i32,
            target_url: Option<&CefString>,
            _target_frame_name: Option<&CefString>,
            _target_disposition: WindowOpenDisposition,
            _user_gesture: i32,
            _popup_features: Option<&PopupFeatures>,
            _window_info: Option<&mut WindowInfo>,
            _client: Option<&mut Option<Client>>,
            _settings: Option<&mut BrowserSettings>,
            _extra_info: Option<&mut Option<DictionaryValue>>,
            _no_javascript_access: Option<&mut i32>,
        ) -> i32 {
            // Enlaces a ventana nueva = pestaña nueva.
            if let Some(url) = target_url {
                let url = url.to_string();
                if url.starts_with("http") || url.starts_with("chrome://") {
                    add_tab(&self.inner, url, true, false);
                    return 1;
                }
            }
            0
        }
        fn on_after_created(&self, browser: Option<&mut Browser>) {
            let Some(browser) = browser else { return };
            let browser = browser.clone();
            log_line(&format!(
                "on_after_created toolbar={} id={}",
                self.is_toolbar,
                browser.identifier()
            ));
            let mut st = self.inner.lock().unwrap();
            st.browsers_open += 1;
            if self.is_toolbar {
                st.toolbar_browser = Some(browser);
                drop(st);
            } else {
                // Asociación EXACTA por la vista dueña del browser. La
                // heurística anterior (pestaña activa sin browser) dejaba
                // que un browser interno/de extensión robara la pestaña y
                // load_url fuera a parar a un browser que no es el visible.
                let idx = tab_index_of_id(&st, &browser, self.tab_id);
                log_line(&format!(
                    "asociado tab_id={} browser_id={} pestana={idx:?}",
                    self.tab_id,
                    browser.identifier()
                ));
                let mut pending = None;
                let mut old_browser = None;
                if let Some(i) = idx {
                    old_browser = std::mem::replace(&mut st.tabs[i].browser, Some(browser.clone()));
                    pending = st.tabs[i].pending_url.take();
                }
                let selftest = st.selftest;
                drop(st);
                drop(old_browser);
                if selftest {
                    log_line(&format!("autoprueba: browser creado pestana={idx:?} pendiente={}", pending.is_some()));
                }
                if let Some(url) = pending {
                    if let Some(frame) = browser.main_frame() {
                        frame.load_url(Some(&CefString::from(url.as_str())));
                    }
                }
            }
            push_state(&self.inner);
        }
        fn do_close(&self, _browser: Option<&mut Browser>) -> i32 {
            0
        }
        fn on_before_close(&self, browser: Option<&mut Browser>) {
            let Some(browser) = browser else { return };
            let id = browser.identifier();
            let mut dropped = Vec::new();
            let quit = {
                let mut st = self.inner.lock().unwrap();
                st.browsers_open -= 1;
                for t in st.tabs.iter_mut() {
                    if t.browser.as_ref().map(|b| b.identifier()) == Some(id) {
                        if let Some(b) = t.browser.take() {
                            dropped.push(b);
                        }
                    }
                }
                st.closing && st.browsers_open <= 0
            };
            drop(dropped);
            if quit {
                quit_message_loop();
            }
        }
    }
}

wrap_request_handler! {
    struct LogitRequestHandler {
        inner: Shared,
        is_toolbar: bool,
        tab_id: u64,
    }
    impl RequestHandler {
        fn on_before_browse(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _user_gesture: i32,
            _is_redirect: i32,
        ) -> i32 {
            let (Some(browser), Some(frame), Some(request)) = (browser, frame, request)
            else {
                return 0;
            };
            if frame.is_main() == 0 {
                return 0;
            }
            let url = CefString::from(&request.url()).to_string();
            // Puente barra->Rust: https://logit.invalid/cmd?m=... (un esquema
            // inventado logit-cmd: nunca llegaba a on_before_browse en Chrome
            // runtime: ningún botón funcionaba en la 2.0.7).
            let cmd_owned;
            let cmd = if let Some(rest) = url.strip_prefix("https://logit.invalid/cmd?m=") {
                cmd_owned = rest.to_string();
                &cmd_owned
            } else if let Some(rest) = url.strip_prefix("logit-cmd:") {
                cmd_owned = rest.to_string();
                &cmd_owned
            } else {
                return 0;
            };
            // Seguridad: una web normal no puede mandar comandos. Solo la
            // barra propia y nuestras páginas internas (logit:*).
            let allowed = if self.is_toolbar {
                true
            } else {
                let st = self.inner.lock().unwrap();
                tab_index_of_id(&st, browser, self.tab_id)
                    .map(|i| st.tabs[i].url.starts_with("logit:"))
                    .unwrap_or(false)
            };
            if allowed {
                let decoded = urldecode(cmd);
                let kind = decoded.split(':').next().unwrap_or("").to_string();
                log_line(&format!("comando recibido: {kind}"));
                // Diferir fuera de on_before_browse: ejecutar navegación
                // (load_url/add_child_view) dentro del callback puede
                // perderse o reentrar en CEF.
                let mut task = CommandTask::new(self.inner.clone(), decoded);
                post_task(ThreadId::UI, Some(&mut task));
            }
            1 // cancela la navegación a logit-cmd:
        }
        fn on_open_urlfrom_tab(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            target_url: Option<&CefString>,
            _target_disposition: WindowOpenDisposition,
            _user_gesture: i32,
        ) -> i32 {
            if let Some(url) = target_url {
                let url = url.to_string();
                if url.starts_with("http") || url.starts_with("chrome://") {
                    add_tab(&self.inner, url, true, false);
                    return 1;
                }
            }
            0
        }
    }
}

wrap_download_handler! {
    struct LogitDownloadHandler {
        inner: Shared,
    }
    impl DownloadHandler {
        fn on_before_download(
            &self,
            _browser: Option<&mut Browser>,
            _download_item: Option<&mut DownloadItem>,
            suggested_name: Option<&CefString>,
            callback: Option<&mut BeforeDownloadCallback>,
        ) -> i32 {
            let name = suggested_name
                .map(|s| s.to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "descarga".into());
            let dir = downloads_dir();
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join(&name);
            self.inner.lock().unwrap().downloading += 1;
            push_state(&self.inner);
            if let Some(cb) = callback {
                // Sin diálogo: directo a Descargas, como un navegador normal.
                cb.cont(Some(&CefString::from(path.to_string_lossy().as_ref())), 0);
            }
            1
        }
        fn on_download_updated(
            &self,
            _browser: Option<&mut Browser>,
            download_item: Option<&mut DownloadItem>,
            _callback: Option<&mut DownloadItemCallback>,
        ) {
            let Some(item) = download_item else { return };
            if item.is_complete() != 0 || item.is_canceled() != 0 || item.is_interrupted() != 0 {
                let name = CefString::from(&item.suggested_file_name()).to_string();
                let path = CefString::from(&item.full_path()).to_string();
                let mut st = self.inner.lock().unwrap();
                st.downloading = (st.downloading - 1).max(0);
                if item.is_complete() != 0 && !path.is_empty() {
                    st.downloads.retain(|(_, p)| p != &path);
                    st.downloads.insert(0, (name, path));
                    st.downloads.truncate(100);
                    save_pairs("descargas.txt", &st.downloads);
                }
                drop(st);
                push_state(&self.inner);
            }
        }
    }
}

wrap_keyboard_handler! {
    struct LogitKeyboardHandler {
        inner: Shared,
        is_toolbar: bool,
    }
    impl KeyboardHandler {
        fn on_pre_key_event(
            &self,
            _browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: Option<&mut OsEvent>,
            _is_keyboard_shortcut: Option<&mut i32>,
        ) -> i32 {
            if self.is_toolbar {
                return 0; // la barra gestiona sus atajos en JS
            }
            let Some(event) = event else { return 0 };
            if event.type_ != KeyEventType::RAWKEYDOWN {
                return 0;
            }
            // cef_event_flags_t: SHIFT=1<<1, CONTROL=1<<2, ALT=1<<3
            let ctrl = event.modifiers & (1 << 2) != 0;
            let shift = event.modifiers & (1 << 1) != 0;
            let alt = event.modifiers & (1 << 3) != 0;
            let vk = event.windows_key_code;
            let cmd = match (ctrl, shift, alt, vk) {
                (true, true, _, 0x4E) => Some("key:ctrl+shift+n"), // N
                (true, true, _, 0x54) => Some("key:ctrl+shift+t"), // T
                (true, _, _, 0x54) => Some("newtab"),
                (true, _, _, 0x57) => Some("key:ctrl+w"),
                (true, _, _, 0x4C) => Some("key:ctrl+l"),
                (true, _, _, 0x46) => Some("key:ctrl+f"),
                (true, _, _, 0x52) => Some("reload"),
                (true, _, _, 0x44) => Some("bookmark"),
                (true, _, _, 0x48) => Some("history"),
                (true, _, _, 0x50) => Some("print"),
                (true, _, _, 0x09) => Some("key:ctrl+tab"),
                (_, _, true, 0x25) => Some("back"),
                (_, _, true, 0x27) => Some("forward"),
                (_, _, _, 0x74) => Some("reload"),     // F5
                (_, _, _, 0x7A) => Some("fullscreen"), // F11
                _ => None,
            };
            match cmd {
                Some(c) => {
                    command(&self.inner, c);
                    1
                }
                None => 0,
            }
        }
    }
}

// ------------------------------------------------------------- delegados
wrap_browser_view_delegate! {
    struct LogitBrowserViewDelegate {
        inner: Shared,
        style: RuntimeStyle,
        is_toolbar: bool,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            if self.is_toolbar {
                let st = self.inner.lock().unwrap();
                Size {
                    width: 0,
                    height: st.cfg.toolbar_h() + st.overlay,
                }
            } else {
                // 0x0 puede hacer que CEF no cree el browser Chrome
                // hasta tener tamaño: dar tamaño real, flex manda luego.
                Size { width: 1280, height: 720 }
            }
        }
    }
    impl BrowserViewDelegate {
        fn on_popup_browser_view_created(
            &self,
            _browser_view: Option<&mut BrowserView>,
            popup_browser_view: Option<&mut BrowserView>,
            _is_devtools: i32,
        ) -> i32 {
            // Popups (DevTools, diálogos de extensiones): ventana propia.
            let mut delegate =
                LogitPopupWindowDelegate::new(Arc::new(Mutex::new(popup_browser_view.cloned())));
            window_create_top_level(Some(&mut delegate));
            1
        }
        fn browser_runtime_style(&self) -> RuntimeStyle {
            self.style
        }
    }
}

wrap_window_delegate! {
    struct LogitPopupWindowDelegate {
        view: Arc<Mutex<Option<BrowserView>>>,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size { width: 900, height: 640 }
        }
    }
    impl PanelDelegate {}
    impl WindowDelegate {
        fn on_window_created(&self, window: Option<&mut Window>) {
            let view = self.view.lock().unwrap().clone();
            let (Some(window), Some(view)) = (window, view.as_ref()) else {
                return;
            };
            let _ = window.set_to_fill_layout();
            let mut v = View::from(view);
            window.add_child_view(Some(&mut v));
            window.show();
        }
        fn window_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::ALLOY
        }
    }
}

wrap_window_delegate! {
    struct LogitWindowDelegate {
        inner: Shared,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size { width: 1280, height: 820 }
        }
    }
    impl PanelDelegate {}
    impl WindowDelegate {
        fn initial_bounds(&self, _window: Option<&mut Window>) -> Rect {
            Rect { x: 80, y: 60, width: 1280, height: 820 }
        }
        fn on_window_created(&self, window: Option<&mut Window>) {
            let Some(window) = window else { return };
            let window = window.clone();
            log_line("ventana creada, mostrando");
            window.set_title(Some(&CefString::from("Logit Browser")));
            // Mostrar ya, antes de crear vistas: si algo de lo de abajo
            // tardara o fallara, la ventana existe y se ve igualmente.
            window.set_bounds(Some(&Rect { x: 80, y: 60, width: 1280, height: 820 }));
            window.show();
            window.activate();
            let b = window.bounds();
            log_line(&format!(
                "ventana visible={} bounds={}x{} en {},{}",
                window.is_visible(), b.width, b.height, b.x, b.y
            ));
            let layout_settings = BoxLayoutSettings {
                horizontal: 0,
                default_flex: 0,
                ..Default::default()
            };
            let _ = window.set_to_box_layout(Some(&layout_settings));
            // Barra propia (Alloy: sin barra de Chrome duplicada).
            let html = {
                let st = self.inner.lock().unwrap();
                themed(TOOLBAR, &st.cfg)
            };
            log_line("creando barra");
            let toolbar = make_view(
                &self.inner,
                &data_uri(&html),
                RuntimeStyle::ALLOY,
                false,
                true,
                0,
            );
            if let Some(toolbar) = toolbar {
                let mut v = View::from(&toolbar);
                window.add_child_view(Some(&mut v));
                set_flex(&window, &toolbar, 0);
                self.inner.lock().unwrap().toolbar_view = Some(toolbar);
            }
            self.inner.lock().unwrap().window = Some(window.clone());

            log_line("barra creada, abriendo pestañas");
            // Primera vez: bienvenida. Si no, sesión restaurada o inicio.
            let (first_run, restaurar) = {
                let st = self.inner.lock().unwrap();
                (!st.cfg.bienvenida, st.cfg.restaurar)
            };
            let mut urls: Vec<String> = Vec::new();
            if let Some(arg) = std::env::args().nth(1) {
                if arg.starts_with("http") {
                    urls.push(arg);
                }
            }
            if urls.is_empty() && restaurar && !first_run {
                if let Ok(txt) = std::fs::read_to_string(data_dir().join("sesion.txt")) {
                    for l in txt.lines() {
                        let u = l.trim().to_string();
                        if !u.is_empty() && !u.starts_with("logit:") && !urls.contains(&u) {
                            urls.push(u);
                        }
                        if urls.len() >= 20 { break; }
                    }
                }
            }
            if first_run {
                // Una sola pestaña de bienvenida, y marcada vista ya: aunque
                // no pulse nada, no vuelve a salir ni se acumula en sesión.
                {
                    let mut st = self.inner.lock().unwrap();
                    st.cfg.bienvenida = true;
                    save_config(&st.cfg);
                }
                add_tab(&self.inner, "logit:welcome".into(), true, false);
            } else {
                if urls.is_empty() {
                    urls.push(self.inner.lock().unwrap().home_url());
                }
                for (i, u) in urls.into_iter().enumerate() {
                    add_tab(&self.inner, u, i == 0, false);
                }
                show_active(&self.inner);
            }
            set_logit_window_icon(&window);
            window.show();
            window.activate();
            log_line("arranque completo");
            if self.inner.lock().unwrap().selftest {
                log_line("autoprueba: inicio");
                let inner = self.inner.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    let mut task = SelfTestTask::new(inner.clone(), 1);
                    post_task(ThreadId::UI, Some(&mut task));
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    let mut task = SelfTestTask::new(inner, 2);
                    post_task(ThreadId::UI, Some(&mut task));
                });
            }
        }
        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
            let mut st = self.inner.lock().unwrap();
            st.save_session();
            st.closing = true;
            if st.browsers_open <= 0 {
                drop(st);
                quit_message_loop();
            }
        }
        fn can_close(&self, _window: Option<&mut Window>) -> i32 {
            let mut st = self.inner.lock().unwrap();
            st.save_session();
            st.closing = true;
            1
        }
        fn window_runtime_style(&self) -> RuntimeStyle {
            // Ventana Alloy con barra y contenido Alloy: combinación que
            // sí crea browsers y carga páginas (ej. 19-23 en Chrome no).
            RuntimeStyle::ALLOY
        }
    }
}

/// Icono propio en la ventana/barra de tareas (antes salía el de Chromium):
/// se extraen los PNG del .ico incrustado en base64 y se fijan en la ventana.
fn set_logit_window_icon(window: &Window) {
    fn b64val(c: u8) -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = include_str!("../assets/icon.ico.b64")
        .bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut ico = Vec::new();
    for chunk in clean.chunks(4) {
        let mut acc: u32 = 0;
        let mut n = 0usize;
        for &c in chunk {
            if c == b'=' { break; }
            match b64val(c) { Some(v) => { acc = (acc << 6) | v as u32; n += 1; } None => return }
        }
        for k in 0..n.saturating_sub(1) {
            ico.push((acc >> (6 * n - 8 * (k + 1))) as u8);
        }
    }
    if ico.len() < 6 { return; }
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let Some(mut image) = image_create() else { return };
    let mut added = 0;
    for i in 0..count {
        let e = 6 + i * 16;
        if e + 16 > ico.len() { break; }
        let size = u32::from_le_bytes([ico[e + 8], ico[e + 9], ico[e + 10], ico[e + 11]]) as usize;
        let off = u32::from_le_bytes([ico[e + 12], ico[e + 13], ico[e + 14], ico[e + 15]]) as usize;
        if off + size <= ico.len() && ico[off..off + 4] == [0x89, b'P', b'N', b'G'] {
            added += image.add_png(1.0, Some(&ico[off..off + size]));
        }
    }
    if added > 0 {
        window.set_window_icon(Some(&mut image.clone()));
        window.set_window_app_icon(Some(&mut image));
        log_line("icono de ventana: Logit fijado");
    }
}

wrap_task! {
    struct SelfTestTask {
        inner: Shared,
        step: i32,
    }
    impl Task {
        fn execute(&self) {
            // Simula clics reales en la barra: su JS send() debe llegar a
            // Rust por el puente y navegar de verdad.
            let tb = self.inner.lock().unwrap().toolbar_browser.clone();
            let js = match self.step {
                1 => "send('newtab')",
                _ => "send('go:example.com')",
            };
            log_line(&format!("autoprueba: paso {} ({js})", self.step));
            if self.step == 2 {
                let st = self.inner.lock().unwrap();
                let tabs = st.tabs.len();
                let welcome = st.tabs.iter().filter(|t| t.url == "logit:welcome").count();
                drop(st);
                log_line(&format!("autoprueba: pestanas={tabs} bienvenidas={welcome}"));
            }
            if let Some(b) = tb {
                if let Some(f) = b.main_frame() {
                    f.execute_java_script(
                        Some(&CefString::from(js)),
                        Some(&CefString::from("logit://toolbar")),
                        0,
                    );
                }
            }
        }
    }
}

wrap_task! {
    struct EnsureBrowserTask {
        inner: Shared,
        idx: usize,
        attempt: i32,
    }
    impl Task {
        fn execute(&self) {
            ensure_browser(&self.inner, self.idx, self.attempt);
        }
    }
}

wrap_task! {
    struct CommandTask {
        inner: Shared,
        msg: String,
    }
    impl Task {
        fn execute(&self) {
            command(&self.inner, &self.msg);
        }
    }
}

wrap_browser_process_handler! {
    struct LogitBrowserProcessHandler {
        inner: Shared,
    }
    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            log_line("contexto CEF inicializado, creando ventana");
            let mut delegate = LogitWindowDelegate::new(self.inner.clone());
            window_create_top_level(Some(&mut delegate));
        }
    }
}

wrap_app! {
    struct LogitApp {
        inner: Shared,
    }
    impl App {
        fn on_before_command_line_processing(
            &self,
            process_type: Option<&CefString>,
            command_line: Option<&mut CommandLine>,
        ) {
            let Some(cmd) = command_line else { return };
            let is_browser = process_type
                .map(|p| p.to_string().is_empty())
                .unwrap_or(true);
            if !is_browser {
                return;
            }
            // Chrome runtime: extensiones como en Chrome.
            cmd.append_switch(Some(&CefString::from("enable-chrome-runtime")));
            let dirs = extension_dirs();
            log_line(&format!(
                "extensiones a cargar: {}",
                dirs.iter().filter_map(|d| d.file_name()).map(|n| n.to_string_lossy().into_owned()).collect::<Vec<_>>().join(",")
            ));
            if !dirs.is_empty() {
                let joined = dirs
                    .iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join(",");
                cmd.append_switch_with_value(
                    Some(&CefString::from("load-extension")),
                    Some(&CefString::from(joined.as_str())),
                );
            }
        }
        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(LogitBrowserProcessHandler::new(self.inner.clone()))
        }
    }
}

/// Extensiones a cargar al arrancar: uBlock Origin Lite incluido junto al
/// exe (si está activado en config) + las propias de %APPDATA%\...\extensiones.
fn extension_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let cfg = load_config();
    if cfg.ublock {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                // uBlock Origin original (MV2, en el código) + Lite (MV3,
                // el que bloquea de verdad en Chromium 158).
                for name in ["uBlockOrigin", "ublock-origin-lite"] {
                    let ext = dir.join("extensions").join(name);
                    if ext.join("manifest.json").exists() {
                        dirs.push(ext);
                    }
                }
            }
        }
    }
    let user_dir = data_dir().join("extensiones");
    let _ = std::fs::create_dir_all(&user_dir);
    if let Ok(entries) = std::fs::read_dir(&user_dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() && p.join("manifest.json").exists() {
                dirs.push(p);
            }
        }
    }
    dirs
}

/// Registra Logit Browser en Windows y abre Aplicaciones predeterminadas.
/// Windows 11 no permite fijarlo en silencio: elige el usuario ahí.
fn register_default_browser() {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let open_cmd = format!("\"{exe}\" \"%1\"");
        let icon = format!("{exe},0");
        let base = r"HKCU\Software\Clients\StartMenuInternet\LogitBrowser";
        let sets: Vec<(String, &str, String)> = vec![
            (base.into(), "", "Logit Browser".into()),
            (format!(r"{base}\DefaultIcon"), "", icon.clone()),
            (format!(r"{base}\shell\open\command"), "", open_cmd.clone()),
            (format!(r"{base}\Capabilities"), "ApplicationName", "Logit Browser".into()),
            (
                format!(r"{base}\Capabilities"),
                "ApplicationDescription",
                "Navegador ligero con extensiones de Chrome".into(),
            ),
            (format!(r"{base}\Capabilities"), "ApplicationIcon", icon),
            (
                format!(r"{base}\Capabilities\URLAssociations"),
                "http",
                "LogitBrowserHTML".into(),
            ),
            (
                format!(r"{base}\Capabilities\URLAssociations"),
                "https",
                "LogitBrowserHTML".into(),
            ),
            (
                r"HKCU\Software\RegisteredApplications".into(),
                "LogitBrowser",
                r"Software\Clients\StartMenuInternet\LogitBrowser\Capabilities".into(),
            ),
            (
                r"HKCU\Software\Classes\LogitBrowserHTML".into(),
                "",
                "Documento HTML de Logit Browser".into(),
            ),
            (
                r"HKCU\Software\Classes\LogitBrowserHTML\shell\open\command".into(),
                "",
                open_cmd,
            ),
        ];
        for (key, name, value) in sets {
            let mut cmd = std::process::Command::new("reg");
            cmd.args(["add", &key, "/f", "/d", &value]);
            if name.is_empty() {
                cmd.arg("/ve");
            } else {
                cmd.args(["/v", name]);
            }
            let _ = cmd.output();
        }
        let _ = std::process::Command::new("explorer")
            .arg("ms-settings:defaultapps?registeredAppUser=LogitBrowser")
            .spawn();
    }
}

fn main() {
    // Que un pánico no deje el proceso invisible sin explicación.
    std::panic::set_hook(Box::new(|info| {
        log_line(&format!("PANICO: {info}"));
    }));
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
    let args = args::Args::new();
    let Some(cmd_line) = args.as_cmd_line() else {
        return;
    };
    let is_browser_process = cmd_line.has_switch(Some(&CefString::from("type"))) != 1;
    if is_browser_process {
        log_line("arranque 2.0.7: proceso principal");
    }
    let shared: Shared = Arc::new(Mutex::new(State::new()));
    let mut app = LogitApp::new(shared.clone());
    let ret = execute_process(Some(args.as_main_args()), Some(&mut app), std::ptr::null_mut());
    if !is_browser_process {
        assert!(ret >= 0, "cannot execute non-browser process");
        return;
    }
    assert_eq!(ret, -1, "cannot execute browser process");

    let profile = data_dir().join("perfil-cef");
    let _ = std::fs::create_dir_all(&profile);
    let mut settings = Settings {
        no_sandbox: 1,
        cache_path: CefString::from(profile.to_string_lossy().as_ref()),
        root_cache_path: CefString::from(data_dir().to_string_lossy().as_ref()),
        persist_session_cookies: 1,
        locale: CefString::from("es"),
        accept_language_list: CefString::from("es-ES,es,en"),
        background_color: 0xFF14161A,
        ..Default::default()
    };
    #[cfg(windows)]
    {
        settings.chrome_app_icon_id = 1;
    }
    log_line("arranque 2.0.7: inicializando CEF");
    assert_eq!(
        initialize(
            Some(args.as_main_args()),
            Some(&settings),
            Some(&mut app),
            std::ptr::null_mut(),
        ),
        1
    );
    run_message_loop();
    shutdown();
}
