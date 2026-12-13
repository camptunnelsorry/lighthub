//! Argument parsing: which command runs, and what its extra arguments mean.
//!
//! The commands themselves live in main.rs. This module only strips the global
//! options and decodes the argument shapes that are easy to get wrong (the
//! `raw` debug command), so those rules can be tested without a device.

use crate::hidpp::HidError;

/// A parsed command line: the global options are separated from the subcommand
/// and its arguments, in whatever order the user typed them.
pub(crate) struct Invocation {
    pub(crate) cmd: String,
    pub(crate) args: Vec<String>,
    pub(crate) lang_arg: Option<String>,
    pub(crate) show_rss: bool,
    pub(crate) device: Option<String>,
}

/// `--lang ja`, `--lang=ja`, `--device c54d`, `--peak-rss` and the like are
/// accepted anywhere, including after the subcommand, so that
/// `liGhtHUB dpi --lang=ja` works as well.
pub(crate) fn parse(raw: &[String]) -> Invocation {
    let mut lang_arg: Option<String> = None;
    let mut device: Option<String> = None;
    let mut show_rss = false;
    let mut args: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < raw.len() {
        let a = raw[i].clone();
        if a == "--peak-rss" {
            show_rss = true;
        } else if let Some(v) = a.strip_prefix("--lang=") {
            lang_arg = Some(v.to_string());
        } else if a == "--lang" {
            lang_arg = raw.get(i + 1).cloned();
            i += 1;
        } else if a == "--device" {
            device = raw.get(i + 1).cloned();
            i += 1;
        } else if let Some(v) = a.strip_prefix("--device=") {
            device = Some(v.to_string());
        } else {
            args.push(a);
        }
        i += 1;
    }
    Invocation {
        cmd: args.first().map(|s| s.as_str()).unwrap_or("").to_string(),
        args,
        lang_arg,
        show_rss,
        device,
    }
}

/// `liGhtHUB raw <hexfid> <func> [hexbytes...] [--idx <n>]`: the argument form
/// of a raw feature call. `None` means the caller should print its usage line.
pub(crate) struct RawCall {
    pub(crate) fid: u16,
    pub(crate) func: u8,
    pub(crate) params: Vec<u8>,
    pub(crate) idx: Option<u8>,
}

pub(crate) fn raw_call(args: &[String]) -> Result<Option<RawCall>, HidError> {
    if args.len() < 2 {
        return Ok(None);
    }
    let fid = u16::from_str_radix(args[0].trim_start_matches("0x"), 16).ok();
    let func = args[1].parse::<u8>().ok();
    let (fid, func) = match (fid, func) {
        (Some(fid), Some(func)) => (fid, func),
        _ => return Ok(None),
    };
    let mut idx = None;
    let mut params: Vec<u8> = Vec::new();
    let mut tokens = args[2..].iter();
    while let Some(a) = tokens.next() {
        if a == "--idx" {
            idx = tokens.next().and_then(|v| v.parse::<u8>().ok());
            continue;
        }
        params.extend(crate::hex_parse(a)?);
    }
    Ok(Some(RawCall {
        fid,
        func,
        params,
        idx,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_device_option_is_a_single_string() {
        assert_eq!(
            parse(&words("--device c54d status")).device.as_deref(),
            Some("c54d")
        );
        assert_eq!(
            parse(&words("status --device=x2")).device.as_deref(),
            Some("x2")
        );
        // the value is consumed, not left behind as a subcommand
        assert_eq!(parse(&words("--device c54d status")).cmd, "status");
        assert_eq!(parse(&words("status")).device, None);
    }

    #[test]
    fn global_options_work_anywhere() {
        for line in ["status --lang=ja --peak-rss", "--lang=ja --peak-rss status"] {
            let inv = parse(&words(line));
            assert_eq!(inv.cmd, "status", "{line}");
            assert_eq!(inv.lang_arg.as_deref(), Some("ja"), "{line}");
            assert!(inv.show_rss, "{line}");
            assert_eq!(inv.args, vec!["status".to_string()], "{line}");
        }
        // the separated form takes the next word as its value
        let inv = parse(&words("--lang ja dpi get"));
        assert_eq!(inv.lang_arg.as_deref(), Some("ja"));
        assert_eq!(inv.args, vec!["dpi".to_string(), "get".to_string()]);
    }

    #[test]
    fn an_unknown_subcommand_reaches_the_usage_path() {
        let inv = parse(&words("deez-nuts"));
        assert_eq!(inv.cmd, "deez-nuts");
    }

    #[test]
    fn no_arguments_is_not_a_command() {
        let inv = parse(&[]);
        assert_eq!(inv.cmd, "");
        assert!(inv.args.is_empty());
    }

    #[test]
    fn raw_call_decodes_its_own_argument_form() {
        let call = raw_call(&words("0x1D4B 1 01ff --idx 2"))
            .expect("valid")
            .expect("complete");
        assert_eq!(call.fid, 0x1D4B);
        assert_eq!(call.func, 1);
        assert_eq!(call.params, vec![0x01, 0xff]);
        assert_eq!(call.idx, Some(2));
        // missing numbers mean "print the usage line", not an error
        assert!(raw_call(&words("0x1D4B")).unwrap().is_none());
        assert!(raw_call(&words("notahex 1")).unwrap().is_none());
        // a bad hex byte is the protocol error, not a usage line
        assert!(raw_call(&words("0x1D4B 1 zz")).is_err());
    }
}
