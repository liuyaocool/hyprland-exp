use hyprland::data::*;
use hyprland::dispatch::*;
use hyprland::prelude::*;

fn main() -> hyprland::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    // println!("{args:?}");
    if args.len() < 2 {
        usage();
    }
    match args[1].as_str() {
        "workspace" => {
            if args.len() < 3 {
                usage();
            }
            match args[2].parse::<i32>() {
                Ok(num) if num >=0 => workspace(get_workspace_id(num as usize)?)?,
                Ok(num) => usage(),
                Err(_) => usage(),
            }
        },
        "movetoworkspacesilent" => {
            if args.len() < 3 {
                usage();
            }
            match args[2].parse::<i32>() {
                Ok(num) if num >=0 => movetoworkspacesilent(get_workspace_id(num as usize)?)?,
                Ok(num) => usage(),
                Err(_) => usage(),
            }
        },
        _ => usage()
    }

    // let cur = Client::get_active()?;

    // let monitors = Monitors::get()?.to_vec();
    // println!("{monitors:#?}");

    // let workspaces = Workspaces::get()?.to_vec();

    // let clients = Clients::get()?.to_vec();
    // println!("{clients:#?}");

    // let active_window = Client::get_active()?;
    // println!("{active_window:#?}");

    // let layers = Layers::get()?;
    // println!("{layers:#?}");

    // let devices = Devices::get()?;
    // println!("{devices:#?}");

    // let version = Version::get()?;
    // println!("{version:#?}");

    // let cursor_pos = CursorPosition::get()?;
    // println!("{cursor_pos:#?}");

    Ok(())
}

fn usage() {
    eprintln!("Usage: ");
    eprintln!("    - workspace [num>=0]");
    eprintln!("    - movetoworkspacesilent [num>=0]");
    std::process::exit(1);
}

fn get_workspace_id(num: usize) -> hyprland::Result<i32> {
    let mut list = Workspaces::get()?.to_vec();
    list.sort_by_key(|ws| ws.id);

    // println!("{list:#?}");
    // println!("{:#?}", list[1]);
    // println!("{}", list[0].id);

    let cur = Workspace::get_active()?;
    let mid = cur.monitor_id;

    // mid.expect("无法获取当前显示器ID");

    let mut count: usize = 0;
    for w in &list {
        if mid == w.monitor_id {
            count += 1;
            if count == num {
                if w.id != cur.id {
                    return Ok(w.id);
                }
                break;
            }
        }
    }
    // if list.len() > num {
    //     Ok(list[num].id)
    // } else {
    //     Ok(-1)
    // }
    Ok(-1)
}

// 跳转workspace
fn workspace(id: i32) -> hyprland::Result<()> {
    if id >= 0 {
        Dispatch::call(DispatchType::Workspace(WorkspaceIdentifierWithSpecial::Id(id)))?;
    }
    Ok(())
}
fn movetoworkspacesilent(id: i32) -> hyprland::Result<()> {
    if id >= 0 {
        // None表示当前窗口
        Dispatch::call(DispatchType::MoveToWorkspaceSilent(WorkspaceIdentifierWithSpecial::Id(id), None))?;
    }
    Ok(())
}