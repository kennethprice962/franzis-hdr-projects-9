//! Minimal command-line interface for the Franzis Hdr Projects 9 helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Franzis Hdr Projects 9 v1.9.2 - Windows helper\n\
     \n\
     USAGE:\n\
         franzis-hdr-projects-9-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Franzis Hdr Projects 9\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Franzis Hdr Projects 9 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
