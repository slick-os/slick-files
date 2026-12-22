use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CenterBox, CssProvider,
    DragSource, DropTarget, Entry, FlowBox, GestureClick, Image, Label, Orientation, Picture,
    Popover, ScrolledWindow, SelectionMode, Separator, Settings, WidgetPaintable,
};
use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, SystemTime};

fn dir_signature(path: &Path) -> Vec<(String, bool, Option<SystemTime>)> {
    let Ok(entries) = fs::read_dir(path) else {
        return Vec::new();
    };
    let mut sig = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let meta = entry.metadata().ok();
        let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
        let modified = meta.and_then(|m| m.modified().ok());
        sig.push((name, is_dir, modified));
    }
    sig.sort_by(|a, b| a.0.cmp(&b.0));
    sig
}

const CSS_LIGHT: &str = include_str!("style_light.css");
const CSS_DARK: &str = include_str!("style_dark.css");

const ICON_FOLDER: &[u8] = include_bytes!("../../slick-shell/assets/folder_tile.png");
const ICON_FOLDER_DESKTOP: &[u8] = include_bytes!("../../slick-shell/assets/folder_desktop.png");
const ICON_FOLDER_DOWNLOADS: &[u8] = include_bytes!("../../slick-shell/assets/folder_downloads.png");
const ICON_FOLDER_PICTURES: &[u8] = include_bytes!("../../slick-shell/assets/folder_pictures.png");
const ICON_FOLDER_DOCUMENTS: &[u8] = include_bytes!("../../slick-shell/assets/folder_documents.png");
const ICON_FOLDER_MUSIC: &[u8] = include_bytes!("../../slick-shell/assets/folder_music.png");
const ICON_FOLDER_PROJECTS: &[u8] = include_bytes!("../../slick-shell/assets/folder_projects.png");
const ICON_FOLDER_PUBLIC: &[u8] = include_bytes!("../../slick-shell/assets/folder_public.png");
const ICON_FOLDER_TEMPLATES: &[u8] = include_bytes!("../../slick-shell/assets/folder_templates.png");
const ICON_FOLDER_VIDEOS: &[u8] = include_bytes!("../../slick-shell/assets/folder_videos.png");
const ICON_FOLDER_HOME: &[u8] = include_bytes!("../../slick-shell/assets/folder_home.png");
const ICON_DOC: &[u8] = include_bytes!("../../slick-shell/assets/file_doc.png");
const ICON_IMG: &[u8] = include_bytes!("../../slick-shell/assets/file_img.png");
const ICON_HOME_SM: &[u8] = include_bytes!("../../slick-shell/assets/home_sm.png");
const ICON_DESKTOP_SM: &[u8] = include_bytes!("../../slick-shell/assets/desktop_sm.png");
const ICON_DOWNLOADS_SM: &[u8] = include_bytes!("../../slick-shell/assets/downloads_sm.png");
const ICON_PICTURES_SM: &[u8] = include_bytes!("../../slick-shell/assets/pictures_sm.png");
const ICON_DOCUMENTS_SM: &[u8] = include_bytes!("../../slick-shell/assets/documents_sm.png");
const ICON_MUSIC_SM: &[u8] = include_bytes!("../../slick-shell/assets/music_sm.png");
const ICON_VIDEOS_SM: &[u8] = include_bytes!("../../slick-shell/assets/videos_sm.png");
const ICON_PROJECTS_SM: &[u8] = include_bytes!("../../slick-shell/assets/projects_sm.png");
const ICON_DRIVE_SM: &[u8] = include_bytes!("../../slick-shell/assets/drive_sm.png");
const ICON_BACK: &[u8] = include_bytes!("../../slick-shell/assets/back.png");
const ICON_BACK_LIGHT: &[u8] = include_bytes!("../../slick-shell/assets/back_light.png");
const ICON_FWD: &[u8] = include_bytes!("../../slick-shell/assets/fwd.png");
const ICON_FWD_LIGHT: &[u8] = include_bytes!("../../slick-shell/assets/fwd_light.png");
const ICON_SEARCH: &[u8] = include_bytes!("../../slick-shell/assets/search_dark.png");
const ICON_SEARCH_LIGHT: &[u8] = include_bytes!("../../slick-shell/assets/search.png");
const ICON_GRID: &[u8] = include_bytes!("../../slick-shell/assets/grid_sm.png");
const ICON_GRID_LIGHT: &[u8] = include_bytes!("../../slick-shell/assets/grid_light.png");
const ICON_FILTER: &[u8] = include_bytes!("../../slick-shell/assets/filter_sm.png");
const ICON_FILTER_LIGHT: &[u8] = include_bytes!("../../slick-shell/assets/filter_light.png");
const ICON_DOTS: &[u8] = include_bytes!("../../slick-shell/assets/dots_sm.png");
const ICON_DOTS_LIGHT: &[u8] = include_bytes!("../../slick-shell/assets/dots_light.png");

fn config_home() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        return PathBuf::from(xdg);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/slick".into());
    PathBuf::from(home).join(".config")
}

fn read_theme() -> String {
    match fs::read_to_string(config_home().join("slickos/theme"))
        .unwrap_or_default()
        .trim()
    {
        "light" => "light".into(),
        _ => "dark".into(),
    }
}

fn apply_theme(provider: &CssProvider, theme: &str) {
    if let Some(settings) = Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(theme == "dark");
    }
    provider.load_from_string(if theme == "dark" { CSS_DARK } else { CSS_LIGHT });
}

fn image_from_bytes(bytes: &'static [u8], size: i32) -> Image {
    let img = Image::new();
    img.set_pixel_size(size);
    if let Ok(tex) = gdk::Texture::from_bytes(&glib::Bytes::from_static(bytes)) {
        img.set_paintable(Some(&tex));
    }
    img
}

fn folder_icon_for(name: &str, home_dir: &Path, path: &Path) -> &'static [u8] {
    if path == home_dir {
        return ICON_FOLDER_HOME;
    }
    match name {
        "Desktop" => ICON_FOLDER_DESKTOP,
        "Downloads" => ICON_FOLDER_DOWNLOADS,
        "Pictures" | "Photos" => ICON_FOLDER_PICTURES,
        "Documents" => ICON_FOLDER_DOCUMENTS,
        "Music" => ICON_FOLDER_MUSIC,
        "Projects" => ICON_FOLDER_PROJECTS,
        "Public" => ICON_FOLDER_PUBLIC,
        "Templates" => ICON_FOLDER_TEMPLATES,
        "Videos" => ICON_FOLDER_VIDEOS,
        _ => ICON_FOLDER,
    }
}

fn is_image_ext(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg")
}

fn is_media_ext(path: &Path) -> bool {
    if is_image_ext(path) {
        return true;
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    matches!(ext.as_str(), "mp4" | "webm" | "mkv" | "mov" | "avi" | "m4v")
}

fn format_bytes(b: u64) -> String {
    if b >= 1024 * 1024 {
        format!("{:.1} MiB", b as f64 / (1024.0 * 1024.0))
    } else if b >= 1024 {
        format!("{:.1} KiB", b as f64 / 1024.0)
    } else {
        format!("{b} B")
    }
}

fn format_mode(mode: u32) -> String {
    let flags = [
        (0o400, 'r'), (0o200, 'w'), (0o100, 'x'),
        (0o040, 'r'), (0o020, 'w'), (0o010, 'x'),
        (0o004, 'r'), (0o002, 'w'), (0o001, 'x'),
    ];
    flags
        .iter()
        .map(|(bit, ch)| if mode & bit != 0 { *ch } else { '-' })
        .collect()
}

fn show_properties_window(app: &Application, path: &Path) {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("/")
        .to_string();
    let win = ApplicationWindow::builder()
        .application(app)
        .title(format!("{name} - Properties"))
        .default_width(340)
        .default_height(240)
        .resizable(false)
        .build();
    win.add_css_class("files-win");

    let box_root = GtkBox::new(Orientation::Vertical, 10);
    box_root.set_margin_top(18);
    box_root.set_margin_bottom(18);
    box_root.set_margin_start(18);
    box_root.set_margin_end(18);

    let is_dir = path.is_dir();
    let hdr = GtkBox::new(Orientation::Horizontal, 12);
    let ic = if is_dir {
        image_from_bytes(ICON_FOLDER, 42)
    } else if is_image_ext(path) {
        image_from_bytes(ICON_IMG, 42)
    } else {
        image_from_bytes(ICON_DOC, 42)
    };
    let title = Label::new(Some(&name));
    title.add_css_class("file-name");
    title.set_halign(Align::Start);
    hdr.append(&ic);
    hdr.append(&title);
    box_root.append(&hdr);
    box_root.append(&Separator::new(Orientation::Horizontal));

    let meta = fs::metadata(path).ok();
    let kind = if is_dir { "Folder" } else { "File" };
    let size_str = if is_dir {
        let count = fs::read_dir(path).map(|r| r.count()).unwrap_or(0);
        format!("{count} item(s)")
    } else {
        meta.as_ref()
            .map(|m| format!("{} ({} bytes)", format_bytes(m.len()), m.len()))
            .unwrap_or_else(|| "Unknown".into())
    };
    let perm_str = meta
        .as_ref()
        .map(|m| {
            format!(
                "{} ({:o})",
                format_mode(m.permissions().mode()),
                m.permissions().mode() & 0o777
            )
        })
        .unwrap_or_else(|| "Unknown".into());
    let loc_str = path
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "/".into());

    for (k, v) in [
        ("Type:", kind.to_string()),
        ("Location:", loc_str),
        ("Size:", size_str),
        ("Permissions:", perm_str),
    ] {
        let row = GtkBox::new(Orientation::Horizontal, 10);
        let kl = Label::new(Some(k));
        kl.set_width_chars(12);
        kl.set_halign(Align::Start);
        let vl = Label::new(Some(&v));
        vl.set_halign(Align::Start);
        vl.set_selectable(true);
        vl.set_wrap(true);
        row.append(&kl);
        row.append(&vl);
        box_root.append(&row);
    }

    win.set_child(Some(&box_root));
    win.present();
}

fn open_image_preview(app: &Application, path: &Path) {
    let win = ApplicationWindow::builder()
        .application(app)
        .title(
            path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Image"),
        )
        .default_width(640)
        .default_height(460)
        .build();
    win.add_css_class("files-win");
    let pic = Picture::for_filename(path);
    pic.set_can_shrink(true);
    win.set_child(Some(&pic));
    win.present();
}

fn open_item(app: &Application, path: &Path, state: &Rc<RefCell<AppState>>) {
    let pick_mode = state.borrow().pick_mode;
    if path.is_dir() {
        navigate_to(state, path.to_path_buf(), true);
    } else if pick_mode == PickMode::File {
        println!("{}", path.display());
        state.borrow().win.close();
    } else if is_media_ext(path) {
        if pick_mode == PickMode::Image {
            if is_image_ext(path) {
                println!("{}", path.display());
                state.borrow().win.close();
            }
        } else if Command::new("slick-media").arg(path).spawn().is_err() && is_image_ext(path) {
            open_image_preview(app, path);
        }
    } else if pick_mode == PickMode::None {
        let _ = Command::new("foot").arg("-e").arg("nano").arg(path).spawn();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PickMode {
    None,
    Image,
    File,
    Save,
}

fn make_ctx_btn(label: &str, danger: bool) -> Button {
    let b = Button::with_label(label);
    b.add_css_class(if danger { "ctx-item-danger" } else { "ctx-item" });
    if let Some(l) = b.child().and_then(|c| c.downcast::<Label>().ok()) {
        l.set_halign(Align::Start);
    }
    b
}

struct AppState {
    app: Application,
    win: ApplicationWindow,
    pick_mode: PickMode,
    selected_path: Option<PathBuf>,
    pick_open_btn: Option<Button>,
    save_entry: Option<Entry>,
    home_dir: PathBuf,
    cwd: PathBuf,
    history: Vec<PathBuf>,
    hist_idx: usize,
    show_hidden: bool,
    search_query: String,
    grid: FlowBox,
    title_lbl: Label,
    status_lbl: Label,
    back_btn: Button,
    fwd_btn: Button,
    nav_buttons: Vec<(PathBuf, Button)>,
}

fn show_context_menu(
    parent: &impl IsA<gtk4::Widget>,
    x: f64,
    y: f64,
    path: PathBuf,
    is_dir: bool,
    state: Rc<RefCell<AppState>>,
) {
    let pop = Popover::new();
    pop.add_css_class("ctx-popover");
    pop.set_parent(parent);
    pop.set_has_arrow(false);
    pop.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));

    let menu_box = GtkBox::new(Orientation::Vertical, 2);
    menu_box.add_css_class("ctx-menu");

    let open_btn = make_ctx_btn("Open", false);
    {
        let pop_c = pop.clone();
        let st_c = Rc::clone(&state);
        let p_c = path.clone();
        open_btn.connect_clicked(move |_| {
            pop_c.popdown();
            let app = st_c.borrow().app.clone();
            open_item(&app, &p_c, &st_c);
        });
    }
    menu_box.append(&open_btn);

    if is_dir {
        let term_btn = make_ctx_btn("Open Terminal Here", false);
        let pop_c = pop.clone();
        let p_c = path.clone();
        term_btn.connect_clicked(move |_| {
            pop_c.popdown();
            let _ = Command::new("foot").current_dir(&p_c).spawn();
        });
        menu_box.append(&term_btn);
    }

    let rename_btn = make_ctx_btn("Rename", false);
    {
        let pop_c = pop.clone();
        let st_c = Rc::clone(&state);
        let p_c = path.clone();
        rename_btn.connect_clicked(move |_| {
            let ren_box = GtkBox::new(Orientation::Vertical, 6);
            ren_box.add_css_class("ctx-menu");
            let entry = Entry::new();
            entry.add_css_class("path-entry");
            let old_name = p_c
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();
            entry.set_text(&old_name);

            let save_btn = Button::with_label("Rename");
            save_btn.add_css_class("tool-btn");
            let do_rename = {
                let pop_r = pop_c.clone();
                let st_r = Rc::clone(&st_c);
                let p_r = p_c.clone();
                let entry_r = entry.clone();
                move || {
                    let new_name = entry_r.text().trim().to_string();
                    if !new_name.is_empty() && !new_name.contains('/') {
                        if let Some(parent_dir) = p_r.parent() {
                            let dest = parent_dir.join(&new_name);
                            if fs::rename(&p_r, &dest).is_ok() {
                                pop_r.popdown();
                                refresh_view(&st_r);
                                return;
                            }
                        }
                    }
                    pop_r.popdown();
                }
            };
            let do_ren_click = do_rename.clone();
            save_btn.connect_clicked(move |_| do_ren_click());
            entry.connect_activate(move |_| do_rename());

            ren_box.append(&entry);
            ren_box.append(&save_btn);
            pop_c.set_child(Some(&ren_box));
            entry.grab_focus();
        });
    }
    menu_box.append(&rename_btn);
    menu_box.append(&Separator::new(Orientation::Horizontal));

    let del_btn = make_ctx_btn("Delete", true);
    {
        let pop_c = pop.clone();
        let st_c = Rc::clone(&state);
        let p_c = path.clone();
        del_btn.connect_clicked(move |_| {
            pop_c.popdown();
            let res = if is_dir {
                fs::remove_dir_all(&p_c)
            } else {
                fs::remove_file(&p_c)
            };
            if res.is_ok() {
                refresh_view(&st_c);
            }
        });
    }
    menu_box.append(&del_btn);

    let prop_btn = make_ctx_btn("Properties", false);
    {
        let pop_c = pop.clone();
        let st_c = Rc::clone(&state);
        let p_c = path;
        prop_btn.connect_clicked(move |_| {
            pop_c.popdown();
            let app = st_c.borrow().app.clone();
            show_properties_window(&app, &p_c);
        });
    }
    menu_box.append(&prop_btn);

    pop.set_child(Some(&menu_box));
    pop.popup();
}

fn show_bg_context_menu(
    parent: &impl IsA<gtk4::Widget>,
    x: f64,
    y: f64,
    state: Rc<RefCell<AppState>>,
) {
    let pop = Popover::new();
    pop.add_css_class("ctx-popover");
    pop.set_parent(parent);
    pop.set_has_arrow(false);
    pop.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));

    let menu_box = GtkBox::new(Orientation::Vertical, 2);
    menu_box.add_css_class("ctx-menu");

    let new_file_btn = make_ctx_btn("New File", false);
    {
        let pop_c = pop.clone();
        let st_c = Rc::clone(&state);
        new_file_btn.connect_clicked(move |_| {
            let box_f = GtkBox::new(Orientation::Vertical, 6);
            box_f.add_css_class("ctx-menu");
            let entry = Entry::new();
            entry.add_css_class("path-entry");
            entry.set_text("untitled.txt");
            let create_btn = Button::with_label("Create File");
            create_btn.add_css_class("tool-btn");
            let do_create = {
                let pop_r = pop_c.clone();
                let st_r = Rc::clone(&st_c);
                let entry_r = entry.clone();
                move || {
                    let name = entry_r.text().trim().to_string();
                    if !name.is_empty() && !name.contains('/') {
                        let cwd = st_r.borrow().cwd.clone();
                        let _ = fs::write(cwd.join(name), "");
                        pop_r.popdown();
                        refresh_view(&st_r);
                        return;
                    }
                    pop_r.popdown();
                }
            };
            let do_click = do_create.clone();
            create_btn.connect_clicked(move |_| do_click());
            entry.connect_activate(move |_| do_create());
            box_f.append(&entry);
            box_f.append(&create_btn);
            pop_c.set_child(Some(&box_f));
            entry.grab_focus();
        });
    }
    menu_box.append(&new_file_btn);

    let new_dir_btn = make_ctx_btn("New Folder", false);
    {
        let pop_c = pop.clone();
        let st_c = Rc::clone(&state);
        new_dir_btn.connect_clicked(move |_| {
            let box_d = GtkBox::new(Orientation::Vertical, 6);
            box_d.add_css_class("ctx-menu");
            let entry = Entry::new();
            entry.add_css_class("path-entry");
            entry.set_text("New Folder");
            let create_btn = Button::with_label("Create Folder");
            create_btn.add_css_class("tool-btn");
            let do_create = {
                let pop_r = pop_c.clone();
                let st_r = Rc::clone(&st_c);
                let entry_r = entry.clone();
                move || {
                    let name = entry_r.text().trim().to_string();
                    if !name.is_empty() && !name.contains('/') {
                        let cwd = st_r.borrow().cwd.clone();
                        let _ = fs::create_dir(cwd.join(name));
                        pop_r.popdown();
                        refresh_view(&st_r);
                        return;
                    }
                    pop_r.popdown();
                }
            };
            let do_click = do_create.clone();
            create_btn.connect_clicked(move |_| do_click());
            entry.connect_activate(move |_| do_create());
            box_d.append(&entry);
            box_d.append(&create_btn);
            pop_c.set_child(Some(&box_d));
            entry.grab_focus();
        });
    }
    menu_box.append(&new_dir_btn);

    let term_btn = make_ctx_btn("Open Terminal Here", false);
    {
        let pop_c = pop.clone();
        let st_c = Rc::clone(&state);
        term_btn.connect_clicked(move |_| {
            pop_c.popdown();
            let cwd = st_c.borrow().cwd.clone();
            let _ = Command::new("foot").current_dir(cwd).spawn();
        });
    }
    menu_box.append(&term_btn);
    menu_box.append(&Separator::new(Orientation::Horizontal));

    let hidden_lbl = if state.borrow().show_hidden {
        "Hide Hidden Files"
    } else {
        "Show Hidden Files"
    };
    let hidden_btn = make_ctx_btn(hidden_lbl, false);
    {
        let pop_c = pop.clone();
        let st_c = Rc::clone(&state);
        hidden_btn.connect_clicked(move |_| {
            pop_c.popdown();
            {
                let mut s = st_c.borrow_mut();
                s.show_hidden = !s.show_hidden;
            }
            refresh_view(&st_c);
        });
    }
    menu_box.append(&hidden_btn);

    let prop_btn = make_ctx_btn("Properties", false);
    {
        let pop_c = pop.clone();
        let st_c = Rc::clone(&state);
        prop_btn.connect_clicked(move |_| {
            pop_c.popdown();
            let (app, cwd) = {
                let s = st_c.borrow();
                (s.app.clone(), s.cwd.clone())
            };
            show_properties_window(&app, &cwd);
        });
    }
    menu_box.append(&prop_btn);

    pop.set_child(Some(&menu_box));
    pop.popup();
}

fn move_into_dir(src: &Path, dest_dir: &Path) -> Result<(), String> {
    if !dest_dir.is_dir() {
        return Err("Destination is not a folder".into());
    }
    if src == dest_dir || dest_dir.starts_with(src) {
        return Err("Cannot move a folder into itself".into());
    }
    if src.parent() == Some(dest_dir) {
        return Ok(());
    }
    let Some(name) = src.file_name() else {
        return Err("Invalid source path".into());
    };
    let dest = dest_dir.join(name);
    if dest.exists() {
        return Err(format!("'{}' already exists in destination", name.to_string_lossy()));
    }
    fs::rename(src, &dest).map_err(|e| format!("Move failed: {e}"))
}

fn attach_folder_drop_target(
    widget: &impl IsA<gtk4::Widget>,
    dest_dir: PathBuf,
    state: Rc<RefCell<AppState>>,
) {
    let drop_target = DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
    let w_enter = widget.as_ref().clone();
    drop_target.connect_enter(move |_, _, _| {
        w_enter.add_css_class("drop-target");
        gdk::DragAction::MOVE
    });
    let w_leave = widget.as_ref().clone();
    drop_target.connect_leave(move |_| {
        w_leave.remove_css_class("drop-target");
    });
    let w_drop = widget.as_ref().clone();
    drop_target.connect_drop(move |_, value, _, _| {
        w_drop.remove_css_class("drop-target");
        let Ok(src_str) = value.get::<String>() else {
            return false;
        };
        let src = PathBuf::from(src_str);
        match move_into_dir(&src, &dest_dir) {
            Ok(()) => {
                refresh_view(&state);
                true
            }
            Err(e) => {
                state.borrow().status_lbl.set_text(&e);
                false
            }
        }
    });
    widget.add_controller(drop_target);
}

fn refresh_view(state: &Rc<RefCell<AppState>>) {
    let (home_dir, cwd, show_hidden, search_q, back_en, fwd_en) = {
        let st = state.borrow();
        let title = if st.cwd == st.home_dir {
            "Home".to_string()
        } else if st.cwd == Path::new("/") {
            "File System".to_string()
        } else {
            st.cwd
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Files")
                .to_string()
        };
        st.title_lbl.set_text(&title);
        for (p, b) in &st.nav_buttons {
            if p == &st.cwd {
                b.add_css_class("active");
            } else {
                b.remove_css_class("active");
            }
        }
        (
            st.home_dir.clone(),
            st.cwd.clone(),
            st.show_hidden,
            st.search_query.to_lowercase(),
            st.hist_idx > 0,
            st.hist_idx + 1 < st.history.len(),
        )
    };

    {
        let st = state.borrow();
        st.back_btn.set_sensitive(back_en);
        st.fwd_btn.set_sensitive(fwd_en);
        while let Some(c) = st.grid.first_child() {
            st.grid.remove(&c);
        }
    }

    let mut entries: Vec<(bool, String, PathBuf, u64)> = Vec::new();
    match fs::read_dir(&cwd) {
        Ok(rd) => {
            for entry in rd.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !show_hidden && name.starts_with('.') {
                    continue;
                }
                if !search_q.is_empty() && !name.to_lowercase().contains(&search_q) {
                    continue;
                }
                let path = entry.path();
                let is_dir = path.is_dir();
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                entries.push((is_dir, name, path, size));
            }
        }
        Err(e) => {
            state
                .borrow()
                .status_lbl
                .set_text(&format!("Cannot read folder: {e}"));
            return;
        }
    }

    entries.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
    });
    let count = entries.len();
    state
        .borrow()
        .status_lbl
        .set_text(&format!("{count} item(s) • {}", cwd.display()));

    let tile_boxes: Rc<RefCell<Vec<(PathBuf, GtkBox)>>> = Rc::new(RefCell::new(Vec::new()));
    let grid = state.borrow().grid.clone();

    for (is_dir, name, path, size) in entries {
        let tile = GtkBox::new(Orientation::Vertical, 6);
        tile.add_css_class("file-tile");
        tile.set_halign(Align::Center);
        tile.set_valign(Align::Start);
        tile.set_size_request(96, 94);
        tile.set_can_focus(true);

        let icon_widget: gtk4::Widget = if is_dir {
            image_from_bytes(folder_icon_for(&name, &home_dir, &path), 58).upcast()
        } else if is_image_ext(&path) && size < 16 * 1024 * 1024 {
            if let Ok(tex) = gdk::Texture::from_file(&gtk4::gio::File::for_path(&path)) {
                let img = Image::from_paintable(Some(&tex));
                img.set_pixel_size(58);
                img.upcast()
            } else {
                image_from_bytes(ICON_IMG, 58).upcast()
            }
        } else if is_image_ext(&path) {
            image_from_bytes(ICON_IMG, 58).upcast()
        } else {
            image_from_bytes(ICON_DOC, 58).upcast()
        };
        icon_widget.set_halign(Align::Center);

        let lbl = Label::new(Some(&name));
        lbl.add_css_class("file-name");
        lbl.set_width_chars(11);
        lbl.set_max_width_chars(12);
        lbl.set_wrap(true);
        lbl.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
        lbl.set_lines(2);
        lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        lbl.set_justify(gtk4::Justification::Center);
        lbl.set_halign(Align::Center);

        tile.append(&icon_widget);
        tile.append(&lbl);

        tile_boxes.borrow_mut().push((path.clone(), tile.clone()));

        let select_fn = {
            let tiles_c = Rc::clone(&tile_boxes);
            let st_c = Rc::clone(state);
            let p_c = path.clone();
            let name_c = name.clone();
            move || {
                for (p, b) in tiles_c.borrow().iter() {
                    if p == &p_c {
                        b.add_css_class("selected");
                    } else {
                        b.remove_css_class("selected");
                    }
                }
                let info = if is_dir {
                    format!("{name_c} • Folder")
                } else {
                    format!("{name_c} • {}", format_bytes(size))
                };
                let mut st_mut = st_c.borrow_mut();
                st_mut.status_lbl.set_text(&info);
                match st_mut.pick_mode {
                    PickMode::Image => {
                        let valid = !is_dir && is_image_ext(&p_c);
                        st_mut.selected_path = if valid { Some(p_c.clone()) } else { None };
                        if let Some(btn) = &st_mut.pick_open_btn {
                            btn.set_sensitive(valid);
                        }
                    }
                    PickMode::File => {
                        let valid = !is_dir;
                        st_mut.selected_path = if valid { Some(p_c.clone()) } else { None };
                        if let Some(btn) = &st_mut.pick_open_btn {
                            btn.set_sensitive(valid);
                        }
                    }
                    PickMode::Save => {
                        if !is_dir {
                            if let Some(entry) = &st_mut.save_entry {
                                entry.set_text(&name_c);
                            }
                        }
                    }
                    PickMode::None => {}
                }
            }
        };

        let left_click = GestureClick::new();
        left_click.set_button(1);
        let state_l = Rc::clone(state);
        let path_l = path.clone();
        let select_l = select_fn.clone();
        left_click.connect_pressed(move |_, n_press, _, _| {
            select_l();
            if n_press == 2 {
                let app = state_l.borrow().app.clone();
                open_item(&app, &path_l, &state_l);
            }
        });
        tile.add_controller(left_click);

        let right_click = GestureClick::new();
        right_click.set_button(3);
        let state_r = Rc::clone(state);
        let path_r = path.clone();
        let tile_r = tile.clone();
        right_click.connect_pressed(move |g, _, x, y| {
            g.set_state(gtk4::EventSequenceState::Claimed);
            select_fn();
            show_context_menu(&tile_r, x, y, path_r.clone(), is_dir, Rc::clone(&state_r));
        });
        tile.add_controller(right_click);

        let drag_src = DragSource::new();
        drag_src.set_actions(gdk::DragAction::MOVE);
        let drag_path = path.to_string_lossy().to_string();
        let tile_for_icon = tile.clone();
        drag_src.connect_prepare(move |src, _, _| {
            let paintable = WidgetPaintable::new(Some(&tile_for_icon));
            src.set_icon(Some(&paintable), 32, 32);
            Some(gdk::ContentProvider::for_value(&drag_path.to_value()))
        });
        tile.add_controller(drag_src);

        if is_dir {
            attach_folder_drop_target(&tile, path.clone(), Rc::clone(state));
        }

        grid.insert(&tile, -1);
    }
}

fn navigate_to(state: &Rc<RefCell<AppState>>, dir: PathBuf, record_history: bool) {
    if !dir.is_dir() {
        return;
    }
    {
        let mut st = state.borrow_mut();
        if st.cwd == dir {
            return;
        }
        st.cwd = dir.clone();
        if record_history {
            let next_idx = st.hist_idx + 1;
            st.history.truncate(next_idx);
            st.history.push(dir);
            st.hist_idx = st.history.len() - 1;
        }
    }
    refresh_view(state);
}

fn make_sidebar_btn(icon: &'static [u8], label: &str) -> Button {
    let btn = Button::new();
    btn.add_css_class("nav-btn");
    let row = GtkBox::new(Orientation::Horizontal, 8);
    row.append(&image_from_bytes(icon, 15));
    let lbl = Label::new(Some(label));
    lbl.set_halign(Align::Start);
    row.append(&lbl);
    btn.set_child(Some(&row));
    btn
}

fn make_pill_btn(
    light_icon: &'static [u8],
    dark_icon: &'static [u8],
    tooltip: &str,
    theme_icons: &Rc<RefCell<Vec<(Image, &'static [u8], &'static [u8])>>>,
) -> Button {
    let b = Button::new();
    b.add_css_class("pill-icon-btn");
    let img = image_from_bytes(light_icon, 14);
    theme_icons
        .borrow_mut()
        .push((img.clone(), light_icon, dark_icon));
    b.set_child(Some(&img));
    b.set_tooltip_text(Some(tooltip));
    b
}

fn apply_icon_theme(
    entries: &[(Image, &'static [u8], &'static [u8])],
    theme: &str,
) {
    let is_dark = theme == "dark";
    for (img, light_b, dark_b) in entries {
        if let Ok(tex) = gdk::Texture::from_bytes(&glib::Bytes::from_static(if is_dark {
            dark_b
        } else {
            light_b
        })) {
            img.set_paintable(Some(&tex));
        }
    }
}

fn build_ui(app: &Application) {
    let provider = Rc::new(CssProvider::new());
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            provider.as_ref(),
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    let init_theme = read_theme();
    apply_theme(&provider, &init_theme);

    let theme_icons: Rc<RefCell<Vec<(Image, &'static [u8], &'static [u8])>>> =
        Rc::new(RefCell::new(Vec::new()));
    let current_theme = Rc::new(RefCell::new(init_theme.clone()));
    let prov_timer = Rc::clone(&provider);
    let icons_timer = Rc::clone(&theme_icons);
    glib::timeout_add_local(Duration::from_millis(500), move || {
        let next = read_theme();
        if *current_theme.borrow() != next {
            apply_theme(&prov_timer, &next);
            apply_icon_theme(&icons_timer.borrow(), &next);
            *current_theme.borrow_mut() = next;
        }
        glib::ControlFlow::Continue
    });

    let mut pick_mode = PickMode::None;
    let mut save_name = String::new();
    let mut dir_arg: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--pick-image" => pick_mode = PickMode::Image,
            "--pick-file" => pick_mode = PickMode::File,
            "--save-file" => pick_mode = PickMode::Save,
            "--save-name" => {
                if let Some(n) = args.next() {
                    save_name = n;
                }
            }
            _ if !a.starts_with("--") && dir_arg.is_none() => dir_arg = Some(a),
            _ => {}
        }
    }

    let home_dir = PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/home/slick".into()));
    let start_dir = dir_arg
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .unwrap_or_else(|| {
            let pics = home_dir.join("Pictures");
            if pick_mode == PickMode::Image && pics.is_dir() {
                pics
            } else {
                home_dir.clone()
            }
        });

    let (mon_w, mon_h) = gtk4::gdk::Display::default()
        .and_then(|d| d.monitors().item(0))
        .and_then(|o| o.downcast::<gtk4::gdk::Monitor>().ok())
        .map(|m| {
            let g = m.geometry();
            (g.width().max(800), g.height().max(600))
        })
        .unwrap_or((1280, 720));

    let win_title = match pick_mode {
        PickMode::Image => "Select Wallpaper",
        PickMode::File => "Open File",
        PickMode::Save => "Save File",
        PickMode::None => "Files",
    };

    let win = ApplicationWindow::builder()
        .application(app)
        .title(win_title)
        .default_width((mon_w * 64 / 100).clamp(620, 1140))
        .default_height((mon_h * 68 / 100).clamp(440, 780))
        .resizable(true)
        .build();
    win.set_size_request(620, 400);
    win.add_css_class("files-win");

    let shell = GtkBox::new(Orientation::Horizontal, 0);

    // Sidebar
    let sidebar = GtkBox::new(Orientation::Vertical, 3);
    sidebar.add_css_class("sidebar");
    let fav_lbl = Label::new(Some("Favorites"));
    fav_lbl.add_css_class("side-section");
    fav_lbl.set_halign(Align::Start);
    sidebar.append(&fav_lbl);

    let mut nav_buttons = Vec::new();
    let places: Vec<(PathBuf, &str, &'static [u8])> = vec![
        (home_dir.clone(), "Home", ICON_HOME_SM),
        (home_dir.join("Desktop"), "Desktop", ICON_DESKTOP_SM),
        (home_dir.join("Downloads"), "Downloads", ICON_DOWNLOADS_SM),
        (home_dir.join("Pictures"), "Pictures", ICON_PICTURES_SM),
        (home_dir.join("Documents"), "Documents", ICON_DOCUMENTS_SM),
        (home_dir.join("Music"), "Music", ICON_MUSIC_SM),
        (home_dir.join("Videos"), "Videos", ICON_VIDEOS_SM),
        (home_dir.join("Projects"), "Projects", ICON_PROJECTS_SM),
        (PathBuf::from("/"), "File System", ICON_DRIVE_SM),
    ];
    for (p, title, ic) in places {
        if !p.exists() {
            let _ = fs::create_dir_all(&p);
        }
        let b = make_sidebar_btn(ic, title);
        sidebar.append(&b);
        nav_buttons.push((p, b));
    }

    // Right pane header
    let right = GtkBox::new(Orientation::Vertical, 0);
    right.add_css_class("right-pane");
    right.set_hexpand(true);
    right.set_vexpand(true);

    let toolbar = CenterBox::new();
    toolbar.add_css_class("toolbar");

    let nav_pill = GtkBox::new(Orientation::Horizontal, 2);
    nav_pill.add_css_class("pill-group");
    let back_btn = make_pill_btn(ICON_BACK, ICON_BACK_LIGHT, "Back", &theme_icons);
    let fwd_btn = make_pill_btn(ICON_FWD, ICON_FWD_LIGHT, "Forward", &theme_icons);
    nav_pill.append(&back_btn);
    nav_pill.append(&fwd_btn);
    toolbar.set_start_widget(Some(&nav_pill));

    let title_lbl = Label::new(Some("Home"));
    title_lbl.add_css_class("folder-title");
    toolbar.set_center_widget(Some(&title_lbl));

    let act_pill = GtkBox::new(Orientation::Horizontal, 2);
    act_pill.add_css_class("pill-group");
    let search_btn = make_pill_btn(ICON_SEARCH, ICON_SEARCH_LIGHT, "Search", &theme_icons);
    let up_btn = make_pill_btn(ICON_GRID, ICON_GRID_LIGHT, "Parent folder", &theme_icons);
    let hidden_btn = make_pill_btn(
        ICON_FILTER,
        ICON_FILTER_LIGHT,
        "Toggle hidden files",
        &theme_icons,
    );
    let more_btn = make_pill_btn(ICON_DOTS, ICON_DOTS_LIGHT, "More options", &theme_icons);
    apply_icon_theme(&theme_icons.borrow(), &init_theme);
    act_pill.append(&search_btn);
    act_pill.append(&up_btn);
    act_pill.append(&hidden_btn);
    act_pill.append(&more_btn);
    toolbar.set_end_widget(Some(&act_pill));

    let search_bar = Entry::new();
    search_bar.set_placeholder_text(Some("Search files in this folder..."));
    search_bar.add_css_class("search-bar");
    search_bar.set_visible(false);

    let grid = FlowBox::new();
    grid.set_max_children_per_line(6);
    grid.set_min_children_per_line(3);
    grid.set_row_spacing(14);
    grid.set_column_spacing(14);
    grid.set_margin_top(10);
    grid.set_margin_bottom(12);
    grid.set_margin_start(16);
    grid.set_margin_end(16);
    grid.set_selection_mode(SelectionMode::None);
    grid.set_valign(Align::Start);

    let scroll = ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);
    scroll.set_child(Some(&grid));

    let status_bar = GtkBox::new(Orientation::Horizontal, 8);
    status_bar.add_css_class("status-bar");
    let status_lbl = Label::new(Some("0 item(s)"));
    status_lbl.set_hexpand(true);
    status_lbl.set_halign(Align::Start);
    status_bar.append(&status_lbl);

    let mut pick_open_btn: Option<Button> = None;
    let mut pick_cancel_btn: Option<Button> = None;
    let mut save_entry: Option<Entry> = None;
    if pick_mode != PickMode::None {
        if pick_mode == PickMode::Save {
            let e = Entry::new();
            e.set_placeholder_text(Some("File name..."));
            if !save_name.is_empty() {
                e.set_text(&save_name);
            }
            e.set_width_chars(24);
            status_bar.append(&e);
            save_entry = Some(e);
        }
        let cancel_b = Button::with_label("Cancel");
        cancel_b.add_css_class("tb-btn");
        let select_b = Button::with_label(if pick_mode == PickMode::Save {
            "Save"
        } else {
            "Select"
        });
        select_b.add_css_class("tb-btn");
        if pick_mode == PickMode::Save {
            select_b.set_sensitive(!save_name.trim().is_empty());
        } else {
            select_b.set_sensitive(false);
        }
        status_bar.append(&cancel_b);
        status_bar.append(&select_b);
        pick_cancel_btn = Some(cancel_b);
        pick_open_btn = Some(select_b);
    }

    right.append(&toolbar);
    right.append(&search_bar);
    right.append(&scroll);
    right.append(&status_bar);

    let state = Rc::new(RefCell::new(AppState {
        app: app.clone(),
        win: win.clone(),
        pick_mode,
        selected_path: None,
        pick_open_btn: pick_open_btn.clone(),
        save_entry: save_entry.clone(),
        home_dir,
        cwd: start_dir.clone(),
        history: vec![start_dir],
        hist_idx: 0,
        show_hidden: false,
        search_query: String::new(),
        grid,
        title_lbl,
        status_lbl,
        back_btn: back_btn.clone(),
        fwd_btn: fwd_btn.clone(),
        nav_buttons: nav_buttons.clone(),
    }));

    for (p, b) in &nav_buttons {
        let st = Rc::clone(&state);
        let dir = p.clone();
        b.connect_clicked(move |_| navigate_to(&st, dir.clone(), true));
    }

    {
        let st = Rc::clone(&state);
        back_btn.connect_clicked(move |_| {
            let target = {
                let mut s = st.borrow_mut();
                if s.hist_idx > 0 {
                    s.hist_idx -= 1;
                    Some(s.history[s.hist_idx].clone())
                } else {
                    None
                }
            };
            if let Some(dir) = target {
                navigate_to(&st, dir, false);
            }
        });
    }
    {
        let st = Rc::clone(&state);
        fwd_btn.connect_clicked(move |_| {
            let target = {
                let mut s = st.borrow_mut();
                if s.hist_idx + 1 < s.history.len() {
                    s.hist_idx += 1;
                    Some(s.history[s.hist_idx].clone())
                } else {
                    None
                }
            };
            if let Some(dir) = target {
                navigate_to(&st, dir, false);
            }
        });
    }
    {
        let st = Rc::clone(&state);
        up_btn.connect_clicked(move |_| {
            let parent = st.borrow().cwd.parent().map(Path::to_path_buf);
            if let Some(p) = parent {
                navigate_to(&st, p, true);
            }
        });
    }
    {
        let st = Rc::clone(&state);
        hidden_btn.connect_clicked(move |_| {
            {
                let mut s = st.borrow_mut();
                s.show_hidden = !s.show_hidden;
            }
            refresh_view(&st);
        });
    }
    {
        let sb = search_bar.clone();
        let st = Rc::clone(&state);
        search_btn.connect_clicked(move |_| {
            let vis = !gtk4::prelude::WidgetExt::is_visible(&sb);
            sb.set_visible(vis);
            if vis {
                sb.grab_focus();
            } else {
                sb.set_text("");
                st.borrow_mut().search_query.clear();
                refresh_view(&st);
            }
        });
    }
    {
        let st = Rc::clone(&state);
        search_bar.connect_changed(move |e| {
            st.borrow_mut().search_query = e.text().to_string();
            refresh_view(&st);
        });
    }
    {
        let st = Rc::clone(&state);
        let more_c = more_btn.clone();
        more_btn.connect_clicked(move |_| {
            show_bg_context_menu(&more_c, 12.0, 26.0, Rc::clone(&st));
        });
    }

    if let Some(e) = save_entry {
        if let Some(btn) = pick_open_btn.clone() {
            e.connect_changed(move |entry| {
                btn.set_sensitive(!entry.text().trim().is_empty());
            });
        }
    }
    if let Some(cancel_b) = pick_cancel_btn {
        let w = win.clone();
        cancel_b.connect_clicked(move |_| w.close());
    }
    if let Some(select_b) = pick_open_btn {
        let st = Rc::clone(&state);
        let w = win.clone();
        select_b.connect_clicked(move |_| {
            let st_b = st.borrow();
            if st_b.pick_mode == PickMode::Save {
                if let Some(entry) = &st_b.save_entry {
                    let name = entry.text().trim().to_string();
                    if !name.is_empty() {
                        println!("{}", st_b.cwd.join(name).display());
                        drop(st_b);
                        w.close();
                    }
                }
            } else if let Some(p) = st_b.selected_path.as_ref() {
                println!("{}", p.display());
                drop(st_b);
                w.close();
            }
        });
    }

    refresh_view(&state);

    for (p, b) in &state.borrow().nav_buttons {
        attach_folder_drop_target(b, p.clone(), Rc::clone(&state));
    }

    let st_watch = Rc::clone(&state);
    let last_cwd = RefCell::new(state.borrow().cwd.clone());
    let last_sig = RefCell::new(dir_signature(&state.borrow().cwd));
    glib::timeout_add_seconds_local(1, move || {
        let cwd = st_watch.borrow().cwd.clone();
        let sig = dir_signature(&cwd);
        if *last_cwd.borrow() != cwd || *last_sig.borrow() != sig {
            *last_cwd.borrow_mut() = cwd;
            *last_sig.borrow_mut() = sig;
            refresh_view(&st_watch);
        }
        glib::ControlFlow::Continue
    });

    let bg_right = GestureClick::new();
    bg_right.set_button(3);
    let st_bg = Rc::clone(&state);
    let scroll_bg = scroll.clone();
    bg_right.connect_pressed(move |_, _, x, y| {
        show_bg_context_menu(&scroll_bg, x, y, Rc::clone(&st_bg));
    });
    scroll.add_controller(bg_right);

    shell.append(&sidebar);
    shell.append(&right);
    win.set_child(Some(&shell));
    win.present();
}

fn main() {
    let has_args = std::env::args().len() > 1;
    let flags = if has_args {
        gtk4::gio::ApplicationFlags::NON_UNIQUE
    } else {
        gtk4::gio::ApplicationFlags::FLAGS_NONE
    };
    let app = Application::builder()
        .application_id("org.slickos.Files")
        .flags(flags)
        .build();
    app.connect_activate(build_ui);
    app.run_with_args::<&str>(&[]);
}
