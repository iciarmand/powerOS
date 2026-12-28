//! powerbox: container tool on Docker or containerd (nerdctl).
//! No Podman. Uses the power-ubuntu image by default.
//!
//! Usage: powerbox <enter|create|list|stop|rm|help> [args]
//! Environment: POWERBOX_RUNTIME=docker|nerdctl (default: docker)

use std::env;
use std::process::{Command, Stdio};

mod names;
use names::{container_name, prefixed_name};

const DEFAULT_IMAGE: &str = "localhost/poweros/ubuntu:26.04";

const USAGE: &str = "\
Usage: powerbox <command> [args]

Commands:
  enter [image] [-- cmd...]   Open a shell (or run cmd) in a container
  create [image] [name]       Create a container without starting it
  list                        List powerbox containers
  stop <name>                 Stop a container
  rm <name>                   Remove a container
  help                        Show this help

Environment:
  POWERBOX_RUNTIME   docker (default) or nerdctl
";

fn runtime() -> String {
    match env::var("POWERBOX_RUNTIME") {
        Ok(value) if !value.is_empty() => value,
        _ => "docker".to_string(),
    }
}

/// Run argv and wait. When quiet is true, output goes to /dev/null.
/// Returns the exit code, 127 when the command cannot start, or 1 when it
/// was stopped by a signal.
fn run_cmd(argv: &[String], quiet: bool) -> i32 {
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..]);
    if quiet {
        cmd.stdout(Stdio::null()).stderr(Stdio::null());
    }
    match cmd.status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(err) => {
            if !quiet {
                eprintln!("powerbox: cannot run {}: {}", argv[0], err);
            }
            127
        }
    }
}

fn ensure_image(image: &str) -> i32 {
    let inspect = vec![
        runtime(),
        "image".to_string(),
        "inspect".to_string(),
        image.to_string(),
    ];
    if run_cmd(&inspect, true) == 0 {
        return 0;
    }
    let pull = vec![runtime(), "pull".to_string(), image.to_string()];
    run_cmd(&pull, false)
}

fn container_exists(name: &str) -> bool {
    let inspect = vec![
        runtime(),
        "container".to_string(),
        "inspect".to_string(),
        name.to_string(),
    ];
    run_cmd(&inspect, true) == 0
}

fn cmd_enter(args: &[String]) -> i32 {
    let mut image = DEFAULT_IMAGE.to_string();
    let mut i = 0;
    if i < args.len() && args[i] != "--" {
        image = args[i].clone();
        i += 1;
    }
    if i < args.len() && args[i] == "--" {
        i += 1;
    }

    let name = match container_name(&image) {
        Ok(name) => name,
        Err(err) => {
            eprintln!("powerbox: {err}");
            return 1;
        }
    };
    if ensure_image(&image) != 0 {
        return 1;
    }

    if !container_exists(&name) {
        let home = env::var("HOME")
            .ok()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "/".to_string());
        let user = env::var("USER")
            .ok()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "power".to_string());
        let home_bind = format!("{home}:/home/{user}:shared");

        let mut create: Vec<String> = vec![
            runtime(),
            "create".to_string(),
            "-it".to_string(),
            "--name".to_string(),
            name.clone(),
            "--hostname".to_string(),
            "powerbox".to_string(),
            "-v".to_string(),
            home_bind,
            "-v".to_string(),
            "/dev:/dev".to_string(),
            "--security-opt".to_string(),
            "label=disable".to_string(),
            image.clone(),
        ];
        if i < args.len() {
            create.extend_from_slice(&args[i..]);
        } else {
            create.push("/bin/bash".to_string());
        }
        if run_cmd(&create, false) != 0 {
            return 1;
        }
    }

    let start = vec![
        runtime(),
        "start".to_string(),
        "-ai".to_string(),
        name,
    ];
    run_cmd(&start, false)
}

fn cmd_create(args: &[String]) -> i32 {
    let image = args
        .first()
        .cloned()
        .unwrap_or_else(|| DEFAULT_IMAGE.to_string());
    let name = if args.len() >= 2 {
        args[1].clone()
    } else {
        match container_name(&image) {
            Ok(name) => name,
            Err(err) => {
                eprintln!("powerbox: {err}");
                return 1;
            }
        }
    };

    if ensure_image(&image) != 0 {
        return 1;
    }

    let create = vec![
        runtime(),
        "create".to_string(),
        "-it".to_string(),
        "--name".to_string(),
        name,
        "--hostname".to_string(),
        "powerbox".to_string(),
        image,
        "/bin/bash".to_string(),
    ];
    run_cmd(&create, false)
}

fn cmd_list() -> i32 {
    let list = vec![
        runtime(),
        "ps".to_string(),
        "-a".to_string(),
        "--filter".to_string(),
        "name=^/powerbox-".to_string(),
        "--format".to_string(),
        "table {{.Names}}\t{{.Image}}\t{{.Status}}".to_string(),
    ];
    run_cmd(&list, false)
}

fn cmd_stop_or_rm(verb: &str, arg: &str) -> i32 {
    let name = prefixed_name(arg);
    let args = vec![runtime(), verb.to_string(), name];
    run_cmd(&args, false)
}

fn run(args: &[String]) -> i32 {
    let Some(cmd) = args.first() else {
        eprint!("{USAGE}");
        return 2;
    };
    let rest = &args[1..];
    match cmd.as_str() {
        "help" | "-h" | "--help" => {
            print!("{USAGE}");
            0
        }
        "enter" => cmd_enter(rest),
        "create" => cmd_create(rest),
        "list" => cmd_list(),
        "stop" | "rm" => {
            if rest.is_empty() {
                eprint!("{USAGE}");
                return 2;
            }
            cmd_stop_or_rm(cmd, &rest[0])
        }
        _ => {
            eprint!("{USAGE}");
            2
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    std::process::exit(run(&args));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_exits_zero() {
        assert_eq!(run(&["help".to_string()]), 0);
        assert_eq!(run(&["--help".to_string()]), 0);
    }

    #[test]
    fn missing_or_unknown_command_exits_2() {
        assert_eq!(run(&[]), 2);
        assert_eq!(run(&["frobnicate".to_string()]), 2);
        assert_eq!(run(&["stop".to_string()]), 2);
    }

    #[test]
    fn runtime_defaults_to_docker() {
        // Only valid when POWERBOX_RUNTIME is not set by the test runner.
        if env::var_os("POWERBOX_RUNTIME").is_none() {
            assert_eq!(runtime(), "docker");
        }
    }
}
