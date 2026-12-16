//! ME-1 R2, S1-S4. Drive the participant boundary with synthetic storage receipts.
use ikadashi_machine::{ReadyId, ReadyPrefix, WriteId};

#[derive(Clone, Copy, Debug)]
enum Event {
    Release(bool),
    DurableThrough(u64),
}

use Event::*;

// Only this adapter knows how the machine is called.
fn observe(trace: &[Event]) -> Vec<u64> {
    let mut machine = ReadyPrefix::default();
    let (mut ready, mut write) = (0, 0);
    trace
        .iter()
        .map(|event| {
            match *event {
                Release(changed) => {
                    ready += 1;
                    let staged = changed.then(|| {
                        write += 1;
                        WriteId(write)
                    });
                    machine.release(ReadyId(ready), staged);
                }
                DurableThrough(n) => machine.observe(WriteId(n)),
            }
            machine.eligible().map_or(0, |id| id.0)
        })
        .collect()
}

#[test]
fn an_empty_ready_inherits_every_earlier_write() {
    let trace = [
        Release(true),
        Release(false),
        Release(true),
        DurableThrough(1),
        DurableThrough(2),
    ];
    assert_eq!(observe(&trace), [0, 0, 0, 2, 3]);
}

#[test]
fn eligible_prefix_matches_the_durable_history() {
    // Enumerate all histories up to five releases, with every legal cumulative
    // receipt between them. The oracle scans the full history at each cut.
    fn visit(trace: &mut Vec<Event>, releases: usize, writes: u64, known: u64) {
        let mut remaining = known;
        let mut expected = 0;
        for event in trace.iter() {
            if let Release(changed) = event {
                if *changed && remaining == 0 {
                    break;
                }
                remaining -= u64::from(*changed);
                expected += 1;
            }
        }
        assert_eq!(
            observe(trace).last().copied().unwrap_or(0),
            expected,
            "{trace:?}"
        );
        if releases < 5 {
            for changed in [false, true] {
                trace.push(Release(changed));
                visit(trace, releases + 1, writes + u64::from(changed), known);
                trace.pop();
            }
        }
        for n in known + 1..=writes {
            trace.push(DurableThrough(n));
            visit(trace, releases, writes, n);
            trace.pop();
        }
    }
    visit(&mut Vec::new(), 0, 0, 0);
}
