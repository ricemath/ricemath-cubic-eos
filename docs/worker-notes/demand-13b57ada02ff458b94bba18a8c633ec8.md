Port the nine Wilson functions to Go, preserving Rust validation and arithmetic order.
Write Go fixture replays and property/error tests first, then implement within the two assigned Go files.
Use existing replay helpers and run focused tests plus the declared project gate.
The required worker record is the only additional path used beyond the two task files.
Read the Rust algorithms and Go helpers; wrote fixture replays and property tests before implementation, including rejected single-phase flash rows.
Confirmed the tests fail on missing Wilson functions, then implemented all nine with shared saturation and flash helpers; focused race tests are running.
The first lint run found one replay helper above its statement limit; split its assertions into helpers. Started the full gate; use writable temporary caches for lint tools.
