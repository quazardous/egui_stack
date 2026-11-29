---
egui_stack: major
---

The `bus` feature moves to bus-contract 1 (from 0.5; no API change in the contract, 1.0 is 0.5 declared stable). `egui_stack::bus::bus_contract` re-exports the new version, so an application moves its own bus-contract to `"1"` and its capability crates to `"0.3"` together with egui_stack.
