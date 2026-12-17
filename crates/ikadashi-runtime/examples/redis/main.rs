//! Interactive, in-memory SET/GET demo. Commands are lines, not RESP frames.
mod kv;
mod mocks;
use ikadashi_runtime::{Fault, Outcome, Request, RequestId, Runtime};
use kv::{Kv, Set};
use mocks::{Disk, Leader, Network};
use std::io::{self, BufRead};

fn main() -> Result<(), Fault> {
    let mut host = Runtime::new(
        Kv::default(),
        Leader::at(0),
        Disk::memory(),
        Network::default(),
    );
    for (n, line) in io::stdin().lock().lines().enumerate() {
        let line = line.map_err(|_| Fault)?;
        let parts: Vec<_> = line.split_whitespace().collect();
        match parts.as_slice() {
            [op, key, value @ ..] if op.eq_ignore_ascii_case("SET") && !value.is_empty() => {
                let request = Request(
                    RequestId(n as u64 + 1),
                    Set(key.to_string(), value.join(" ")),
                );
                host.propose(request.clone())?;
                while host.drive()? {}
                match host.outcome(&request) {
                    Outcome::Executed(()) => println!("OK"),
                    Outcome::Conflict => println!("ERR request conflict"),
                    Outcome::Unknown => println!("ERR outcome unknown"),
                }
            }
            [op, key] if op.eq_ignore_ascii_case("GET") => {
                let reply = host.read(key.to_string())?;
                while host.drive()? {}
                match reply.try_recv().map_err(|_| Fault)? {
                    Some(value) => println!("{value}"),
                    None => println!("(nil)"),
                }
            }
            _ => println!("ERR use SET key value or GET key"),
        }
    }
    Ok(())
}
