# Writing a Heuristic

Rayhunter detects potential cell-site simulator (IMSI catcher) behavior using modular **analyzers** in `lib/src/analysis/`. Each analyzer inspects decoded cellular messages and emits events with a severity level (`Informational`, `Low`, `Medium`, or `High`).

## 1. Create the Analyzer Module

Create a new file under `lib/src/analysis/`, for example `lib/src/analysis/my_heuristic.rs`, and implement the `Analyzer` trait:

```rust
use std::borrow::Cow;

use crate::analysis::analyzer::{Analyzer, Event, EventType, Severity};
use crate::analysis::information_element::InformationElement;

pub struct MyHeuristicAnalyzer;

impl Analyzer for MyHeuristicAnalyzer {
    fn get_name(&self) -> Cow<'_, str> {
        Cow::from("My Heuristic")
    }

    fn get_description(&self) -> Cow<'_, str> {
        Cow::from("Tests for a specific suspicious cellular signaling pattern.")
    }

    fn get_version(&self) -> u32 {
        1
    }

    fn analyze_information_element(
        &mut self,
        ie: &InformationElement,
        _packet_num: usize,
    ) -> Option<Event> {
        // Inspect `ie` and return `Some(Event { ... })` when a pattern matches.
        let _ = ie;
        None
    }
}
```

Export the module in `lib/src/analysis/mod.rs`.

## 2. Register in the Harness and Config

1. Add a boolean toggle for your heuristic to `AnalyzerConfig` in `lib/src/analysis/analyzer.rs` (with `#[serde(default = "default_true")]` or `false` if experimental).
2. Wire it into `Harness::new_with_config` in `lib/src/analysis/analyzer.rs` so it is instantiated when enabled.
3. Add the corresponding config option to `daemon/web/` (the configuration UI) and `doc/heuristics.md`.

## 3. Add Unit Tests

Add unit tests inside your analyzer module covering:
* **Positive cases:** packets that should trigger an alert at the expected severity.
* **Negative cases:** normal network traffic that must not trigger false positives.
* **State transitions:** if your analyzer is stateful, verify resets and edge cases.

Run tests and formatting checks before opening a PR:

```bash
cargo fmt --all
cargo test
cargo clippy
```

You can also validate your heuristic against real `.qmdl` captures using `rayhunter-check`:

```bash
cargo run --bin rayhunter-check -- path/to/capture.qmdl
```
