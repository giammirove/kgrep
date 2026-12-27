#![allow(warnings)]
mod rt;
mod generated;
mod ripgrep;
mod runtime;

fn main() { runtime::reset_sigpipe(); std::process::exit(generated::bgrep_main() as i32) }
