# rust-journey

My Rust learning log: 30 weeks, one commit every day I code.
The plan and tracker live in `Rust_DSA_Placement_Tracker.xlsx` (one folder up).

## Layout

| Folder | What | Plan unit |
|---|---|---|
| `hello/` | Day 0 smoke test | U01 |
| `p1-port/` | A program I already wrote in another language, ported to Rust | U24-U25 |
| `p2-tokenizer/` | Zero-copy tokenizer + custom iterator adapter | U38 |
| `p3-tree/` | Rc/RefCell tree, then arena rewrite | U50 |
| `kv/` | The main project: a key-value store, from CLI to async server | U57 onward (P3-P5) |
| `dsa/` | A2Z problems re-solved in Rust | U110 |

Create each folder when you reach its unit: `cargo new p1-port` from this folder adds it to the workspace.

## Daily loop

```powershell
bacon clippy        # leave running in a side terminal
cargo run -p hello  # run one crate
cargo test          # run every test in the workspace
```

Before every build: predict whether it compiles and which error you'll get. Log misses in the Error Journal tab.
