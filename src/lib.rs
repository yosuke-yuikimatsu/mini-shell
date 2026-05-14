use is_executable::IsExecutable;
use std::collections::HashSet;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;

fn clear_empty(args: &str, ch: char) -> String {
    let mut prev: usize = 0;
    let mut cleared_args = String::with_capacity(args.len());
    let mut single_quote_found = false;

    for (i, elem) in args.chars().enumerate() {
        if elem == ch {
            if single_quote_found {
                single_quote_found = false;
                if prev + 1 == i {
                    prev = i;
                    continue;
                } else {
                    cleared_args.push_str(&args[prev..=i]);
                }
            } else {
                single_quote_found = true;
                let step = match prev {
                    0 => prev,
                    _ => prev + 1,
                };
                if step < i {
                    cleared_args.push_str(&args[step..i]);
                }
            }
            prev = i;
        }
    }

    if prev < args.len() {
        let step = match prev {
            0 => prev,
            _ => prev + 1,
        };
        cleared_args.push_str(&args[step..args.len()])
    }

    cleared_args
}

pub fn parse_quotes(args: &str, quote: char) -> Vec<(&str, bool)> {
    if args.is_empty() {
        return Vec::new();
    }
    let mut single_quote_found = false;
    let mut new_args_marked = Vec::<(&str, bool)>::new();
    let mut prev = 0;

    for (i, elem) in args.chars().enumerate() {
        if elem == quote {
            if single_quote_found {
                new_args_marked.push((&args[prev + 1..i], true));
                single_quote_found = false;
            } else {
                let step = match prev {
                    0 => prev,
                    _ => prev + 1,
                };
                new_args_marked.push((&args[step..i], false));
                single_quote_found = true;
            }
            prev = i;
        }
    }

    if prev < args.len() {
        let step = match prev {
            0 => prev,
            _ => prev + 1,
        };
        new_args_marked.push((&args[step..args.len()], false));
    }

    new_args_marked
}

pub fn parse_args(args: &str) -> Vec<String> {
    let cleared_args = clear_empty(args, '"');
    let marked_double_quotes = parse_quotes(&cleared_args, '"');
    let mut unprocessed_args = String::new();

    for (dqstring, quoted) in marked_double_quotes {
        match quoted {
            true => {
                let dqreplaced = dqstring.replace(' ', "\x1F");
                unprocessed_args.push_str(&dqreplaced);
            }
            false => {
                let cleared_single_quotes = clear_empty(dqstring, '\'');
                let marked_single_quotes = parse_quotes(&cleared_single_quotes, '\'');
                for (sqstring, quoted) in marked_single_quotes {
                    match quoted {
                        true => {
                            let sqreplaced = sqstring.replace(' ', "\x1F");
                            unprocessed_args.push_str(&sqreplaced);
                        }
                        false => {
                            unprocessed_args.push_str(sqstring);
                        }
                    }
                }
            }
        }
    }

    let mut args = Vec::new();
    for split in unprocessed_args.split_whitespace() {
        let restored = split.replace('\x1F', " ");
        args.push(restored);
    }

    args
}

pub fn find_path_executables() -> Vec<(OsString, PathBuf)> {
    let path = env::var("PATH").unwrap_or_default();
    let path_dirs = path.split(":").collect::<Vec<&str>>();
    let mut executable_binaries: Vec<(OsString, PathBuf)> = Vec::new();

    for path in &path_dirs {
        let dir = match fs::read_dir(path) {
            Ok(res) => res,
            Err(_) => {
                continue;
            }
        };

        for entry in dir {
            let entry = entry.unwrap();
            if entry.path().is_executable() {
                let mode_number = entry.metadata().unwrap().mode();
                if (mode_number & 0o100) != 0 {
                    executable_binaries.push((entry.file_name(), entry.path()));
                }
            }
        }
    }

    executable_binaries
}

pub fn create_command_pool() -> HashSet<String> {
    let mut command_pool = HashSet::<String>::new();
    command_pool.insert(String::from("echo"));
    command_pool.insert(String::from("type"));
    command_pool.insert(String::from("exit"));
    command_pool.insert(String::from("pwd"));
    command_pool.insert(String::from("cd"));

    command_pool
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_clear_empty_single_quotes() {
        let args_1 = "hello''world";
        let res_1 = clear_empty(args_1, '\'');

        let args_2 = "'hello''''world'";
        let res_2 = clear_empty(args_2, '\'');

        let args_3 = "hello";
        let res_3 = clear_empty(args_3, '\'');

        let args_4 = "hello    world";
        let res_4 = clear_empty(args_4, '\'');
        assert_eq!(res_1, String::from("helloworld"));
        assert_eq!(res_2, String::from("'hello''world'"));
        assert_eq!(res_3, String::from("hello"));
        assert_eq!(res_4, String::from("hello    world"));
    }

    #[test]
    fn test_clear_empty_double_quotes() {
        let args_1 = "\"\"";
        let res_1 = clear_empty(args_1, '\"');
        let args_2 = "'hello'\"\"'world'";
        let res_2 = clear_empty(args_2, '\"');
        assert_eq!(res_1, "");
        assert_eq!(res_2, "'hello''world'");
    }

    #[test]
    fn test_parser_neat() {
        let args1 = "\"quz hello\"   \"bar\" ";
        let res_1 = parse_args(args1);
        let args2 = "\"hello's\" 'worlds'\"how're you\"";
        let res_2 = parse_args(args2);
        assert_eq!(res_1, vec!["quz hello", "bar"]);
        assert_eq!(res_2, vec!["hello's", "worldshow're you"])
    }
}
