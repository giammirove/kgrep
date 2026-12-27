#![allow(warnings)]
// Rust's own start routine looks for the stack's limits in /proc, on every run.
#![cfg_attr(all(target_env = "gnu", not(test)), no_main)]
mod cpu;
mod faster;
mod ordered;
mod rt;
mod generated;
mod ripgrep;
mod runtime;

fn start() -> ! { cpu::check(); runtime::reset_sigpipe(); runtime::keep_memory(); std::process::exit(generated::bgrep_main() as i32) }

#[cfg(all(target_env = "gnu", not(test)))]
#[unsafe(no_mangle)]
extern "C" fn main(_: i32, _: *const *const u8) -> i32 { crate::start() }
#[cfg(any(not(target_env = "gnu"), test))]
fn main() { start(); }
