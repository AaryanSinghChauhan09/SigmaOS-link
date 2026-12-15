// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI for the SigmaOS `link` port — faithful to GNU coreutils
//! link: parse_gnu_standard_options_only (getopt_long, permuting,
//! --help/--version only), missing/extra operand diagnostics with
//! locale quoting, and quoteaf shell-escape-always syscall errors.
#![forbid(unsafe_code)]

use sigmaos_link::{do_link, errno_str, lc_messages_is_en, quote_locale, quoteaf};
use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

fn prog() -> Vec<u8> {
    env::args_os()
        .next()
        .map(|s| s.as_bytes().to_vec())
        .unwrap_or_else(|| b"link".to_vec())
}

fn usage_full(p: &[u8], en_locale: bool) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"Usage: ");
    v.extend_from_slice(p);
    v.extend_from_slice(b" FILE1 FILE2\n  or:  ");
    v.extend_from_slice(p);
    v.extend_from_slice(b" OPTION\nCall the link function to create a link named FILE2 to an existing FILE1.\n\n      --help        display this help and exit\n      --version     output version information and exit\n\nGNU coreutils online help: <https://www.gnu.org/software/coreutils/>\n");
    if !en_locale {
        v.extend_from_slice(
            b"Report any translation bugs to <https://translationproject.org/team/>\n",
        );
    }
    v.extend_from_slice(b"Full documentation <https://www.gnu.org/software/coreutils/link>\nor available locally via: info '(coreutils) link invocation'\n");
    v
}

fn version() -> &'static str {
    "link (GNU coreutils) 9.4\n\
Copyright (C) 2023 Free Software Foundation, Inc.\n\
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\n\
This is free software: you are free to change and redistribute it.\n\
There is NO WARRANTY, to the extent permitted by law.\n\
\n\
Written by Michael Stone.\n"
}

fn try_help(p: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"Try '");
    out.extend_from_slice(p);
    out.extend_from_slice(b" --help' for more information.\n");
    out
}

fn opt_error(p: &[u8], msg: &[u8]) -> ExitCode {
    let mut err = io::stderr().lock();
    let _ = err.write_all(p);
    let _ = err.write_all(b": ");
    let _ = err.write_all(msg);
    let _ = err.write_all(b"\n");
    let _ = err.write_all(&try_help(p));
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let p = prog();
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let args: Vec<Vec<u8>> = args.iter().map(|a| a.as_bytes().to_vec()).collect();

    // getopt_long with only --help/--version (no_argument), GNU
    // permutation: options recognized anywhere before "--".
    const LNAME: [&str; 2] = ["help", "version"];
    const LVAL: [u8; 2] = [0, 1]; // 0 = help, 1 = version

    let mut operands: Vec<&[u8]> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == b"--" {
            operands.extend(args[i + 1..].iter().map(|x| x.as_slice()));
            break;
        }
        if a.len() >= 2 && a[0] == b'-' && a[1] == b'-' {
            let rest = &a[2..];
            let eqpos = rest.iter().position(|&b| b == b'=');
            let name = match eqpos {
                Some(pos) => &rest[..pos],
                None => rest,
            };
            let chosen = if let Some(k) = LNAME.iter().position(|n| n.as_bytes() == name) {
                Some(k)
            } else {
                let m: Vec<usize> = LNAME
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.as_bytes().starts_with(name))
                    .map(|(i, _)| i)
                    .collect();
                if m.len() == 1 {
                    Some(m[0])
                } else if m.is_empty() {
                    None
                } else {
                    let mut msg = Vec::new();
                    msg.extend_from_slice(b"option '--");
                    msg.extend_from_slice(rest);
                    msg.extend_from_slice(b"' is ambiguous; possibilities: ");
                    for (j, &idx) in m.iter().enumerate() {
                        if j > 0 {
                            msg.push(b' ');
                        }
                        msg.extend_from_slice(b"'--");
                        msg.extend_from_slice(LNAME[idx].as_bytes());
                        msg.push(b'\'');
                    }
                    return opt_error(&p, &msg);
                }
            };
            let k = match chosen {
                Some(k) => k,
                None => {
                    let mut msg = Vec::new();
                    msg.extend_from_slice(b"unrecognized option '--");
                    msg.extend_from_slice(rest);
                    msg.push(b'\'');
                    return opt_error(&p, &msg);
                }
            };
            if eqpos.is_some() {
                let mut msg = Vec::new();
                msg.extend_from_slice(b"option '--");
                msg.extend_from_slice(LNAME[k].as_bytes());
                msg.extend_from_slice(b"' doesn't allow an argument");
                return opt_error(&p, &msg);
            }
            let mut out = io::stdout().lock();
            if LVAL[k] == 0 {
                let _ = out.write_all(&usage_full(&p, lc_messages_is_en()));
            } else {
                let _ = out.write_all(version().as_bytes());
            }
            return ExitCode::SUCCESS;
        }
        if a.len() >= 2 && a[0] == b'-' {
            // No short options exist: first char is always invalid.
            let c = a[1];
            let mut msg = Vec::new();
            msg.extend_from_slice(b"invalid option -- '");
            msg.push(c);
            msg.push(b'\'');
            return opt_error(&p, &msg);
        }
        operands.push(a.as_slice());
        i += 1;
    }

    if operands.len() < 2 {
        let mut msg = Vec::new();
        if operands.is_empty() {
            msg.extend_from_slice(b"missing operand");
        } else {
            msg.extend_from_slice(b"missing operand after ");
            msg.extend_from_slice(&quote_locale(operands[0]));
        }
        return opt_error(&p, &msg);
    }
    if operands.len() > 2 {
        let mut msg = Vec::new();
        msg.extend_from_slice(b"extra operand ");
        msg.extend_from_slice(&quote_locale(operands[2]));
        return opt_error(&p, &msg);
    }

    // link(FILE1, FILE2): FILE2 is the new link name.
    match do_link(operands[0], operands[1]) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let mut err = io::stderr().lock();
            let _ = err.write_all(&p);
            let _ = err.write_all(b": cannot create link ");
            let _ = err.write_all(&quoteaf(operands[1]));
            let _ = err.write_all(b" to ");
            let _ = err.write_all(&quoteaf(operands[0]));
            let _ = err.write_all(b": ");
            let _ = err.write_all(&errno_str(e));
            let _ = err.write_all(b"\n");
            ExitCode::FAILURE
        }
    }
}
