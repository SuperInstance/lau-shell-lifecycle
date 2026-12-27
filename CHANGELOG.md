# Changelog

## 0.2.0

- `Timeout` and `Error` end a shell from any state but `Dead`. `HeartbeatReceived` no longer changes the state.
- `kill` clears the `parent_id` of the children. `max_children` counts live children.
- `lineage` stops on a loop in loaded data. Counters saturate.
