#![forbid(unsafe_code)]
use sigmaos_link::link;
use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "--version") {
        println!("Usage: link FILE1 FILE2\n\nIn the 1st form, create a link to FILE1 named FILE2.\n\n      --help        display this help and exit\n      --version     output version information and exit");
        return ExitCode::SUCCESS;
    }
    if args.len() != 2 {
        eprintln!("link: missing operand");
        eprintln!("Try 'link --help' for more information.");
        return ExitCode::from(1);
    }
    match link(&args[0], &args[1]) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(
                io::stderr(),
                "link: cannot create link '{}' to '{}': {}",
                args[1],
                args[0],
                e
            );
            ExitCode::from(1)
        }
    }
}
