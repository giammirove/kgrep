#![allow(warnings)]
mod cpu;
mod faster;
mod rt;
mod generated;
mod ripgrep;
mod runtime;

fn main() { cpu::check(); runtime::reset_sigpipe(); runtime::keep_memory(); std::process::exit(generated::bgrep_main() as i32) }
