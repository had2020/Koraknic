use crate::{
    remote_shell::{run_command, run_command_with_result},
    remote_updates::CMP::{FileUpdate, ShellExec},
};
use std::fs::read;
use std::process::Command;

pub enum CMP {
    ShellExec,
    FilePush,
    FilePull,
    Run,
    Check,
    FileUpdate,
}

/*
pub fn dispatch_cmp(cmp: CMP, arg: String) {
    match cmp {
        ShellExec => {
            run_command(arg);
        }
        FilePush => {
            let code = std::fs::read(arg.clone())
                .expect(&format!("Failed to read filepath: {}", arg.clone()));
        }
        FilePull => {}
        Run => {}
        Check => {}
        FileUpdate => {}
    }
}
*/
