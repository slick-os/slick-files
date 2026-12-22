use std::collections::HashMap;
use std::process::Command;

use gtk4::gio;
use gtk4::gio::prelude::FileExt;
use gtk4::glib::{self, VariantTy};

const BUS_NAME: &str = "org.freedesktop.impl.portal.desktop.slick";
const OBJECT_PATH: &str = "/org/freedesktop/portal/desktop";

const INTROSPECTION_XML: &str = r#"
<node>
  <interface name="org.freedesktop.impl.portal.FileChooser">
    <method name="OpenFile">
      <arg type="o" name="handle" direction="in"/>
      <arg type="s" name="app_id" direction="in"/>
      <arg type="s" name="parent_window" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="a{sv}" name="options" direction="in"/>
      <arg type="u" name="response" direction="out"/>
      <arg type="a{sv}" name="results" direction="out"/>
    </method>
    <method name="SaveFile">
      <arg type="o" name="handle" direction="in"/>
      <arg type="s" name="app_id" direction="in"/>
      <arg type="s" name="parent_window" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="a{sv}" name="options" direction="in"/>
      <arg type="u" name="response" direction="out"/>
      <arg type="a{sv}" name="results" direction="out"/>
    </method>
    <method name="SaveFiles">
      <arg type="o" name="handle" direction="in"/>
      <arg type="s" name="app_id" direction="in"/>
      <arg type="s" name="parent_window" direction="in"/>
      <arg type="s" name="title" direction="in"/>
      <arg type="a{sv}" name="options" direction="in"/>
      <arg type="u" name="response" direction="out"/>
      <arg type="a{sv}" name="results" direction="out"/>
    </method>
  </interface>
</node>
"#;

fn run_picker(args: Vec<String>) -> Option<String> {
    let out = Command::new("slick-files").args(&args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let line = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()?
        .trim()
        .to_string();
    if line.is_empty() {
        return None;
    }
    Some(gio::File::for_path(&line).uri().into())
}

fn extract_current_folder(options: &HashMap<String, glib::Variant>) -> Option<String> {
    let v = options.get("current_folder")?;
    if v.is_type(VariantTy::BYTE_STRING) {
        let bytes = v.get::<Vec<u8>>()?;
        let s = String::from_utf8_lossy(&bytes)
            .trim_end_matches('\0')
            .to_string();
        if !s.is_empty() {
            return Some(s);
        }
    }
    None
}

fn extract_current_name(options: &HashMap<String, glib::Variant>) -> Option<String> {
    options
        .get("current_name")
        .and_then(|v| v.get::<String>())
        .filter(|s| !s.is_empty())
}

fn return_portal_result(invocation: gio::DBusMethodInvocation, uri: Option<String>) {
    let mut results: HashMap<String, glib::Variant> = HashMap::new();
    let response: u32 = if let Some(u) = uri {
        results.insert("uris".to_string(), vec![u].into());
        0
    } else {
        1
    };
    invocation.return_value(Some(&(response, results).into()));
}

fn main() {
    let main_loop = glib::MainLoop::new(None, false);
    let node = gio::DBusNodeInfo::for_xml(INTROSPECTION_XML).expect("valid portal XML");
    let iface = node
        .lookup_interface("org.freedesktop.impl.portal.FileChooser")
        .expect("FileChooser interface");

    let _owner = gio::bus_own_name(
        gio::BusType::Session,
        BUS_NAME,
        gio::BusNameOwnerFlags::NONE,
        move |conn, _| {
            let iface = iface.clone();
            let reg_conn = conn.clone();
            let _ = reg_conn
                .register_object(OBJECT_PATH, &iface)
                .method_call(move |_conn, _sender, _path, _iface, method, params, invocation| {
                    let parsed: Option<(
                        glib::Variant,
                        String,
                        String,
                        String,
                        HashMap<String, glib::Variant>,
                    )> = params.get();
                    let Some((_handle, _app_id, _parent, _title, options)) = parsed else {
                        invocation.return_error(
                            gio::DBusError::InvalidArgs,
                            "invalid FileChooser arguments",
                        );
                        return;
                    };

                    let mut args = Vec::new();
                    match method {
                        "OpenFile" => {
                            args.push("--pick-file".to_string());
                        }
                        "SaveFile" | "SaveFiles" => {
                            args.push("--save-file".to_string());
                            if let Some(name) = extract_current_name(&options) {
                                args.push("--save-name".to_string());
                                args.push(name);
                            }
                        }
                        _ => {
                            invocation.return_error(
                                gio::DBusError::UnknownMethod,
                                &format!("unknown method: {method}"),
                            );
                            return;
                        }
                    }
                    if let Some(dir) = extract_current_folder(&options) {
                        args.push(dir);
                    }

                    let (tx, rx) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        let _ = tx.send(run_picker(args));
                    });
                    let mut inv = Some(invocation);
                    glib::timeout_add_local(std::time::Duration::from_millis(25), move || {
                        if let Ok(uri) = rx.try_recv() {
                            if let Some(i) = inv.take() {
                                return_portal_result(i, uri);
                            }
                            glib::ControlFlow::Break
                        } else {
                            glib::ControlFlow::Continue
                        }
                    });
                })
                .build();
        },
        |_, _| {},
        |_, name| {
            eprintln!("slick-portal: failed to acquire D-Bus name '{name}'");
        },
    );

    main_loop.run();
}
