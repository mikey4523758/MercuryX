MercuryX

MercuryX is a high-performance stock exchange backend built in Rust. I made this to get hands-on with low-latency systems, concurrency, and designing something closer to real trading infrastructure instead of typical CRUD apps.

Installation

Make sure you have Docker running, then:

docker-compose up --build
Usage

Once it's running, open:

http://localhost:5173

To run benchmarks:

cargo bench -p benchmarks
Features

Order book implemented with BTreeMap for $O(\log N)$ inserts and matching

Event sourcing with Postgres so trades are persisted and recoverable

Matching engine runs on its own thread (actor-style) to avoid lock contention

WebSocket streaming for real-time order book + trade updates

Performance Benchmarks
Throughput: $500,000+$ orders per second.
Latency: Sub-millisecond $p99$
.Memory: Zero-allocation matching loop (once orders are in the book).

What This Project Shows

Experience building low-latency systems

Strong understanding of concurrency and async in Rust

Working with event-driven architecture + database durability

Ability to design and ship something end-to-end (Docker, infra, etc.)

Contributing

If you want to mess around with it or improve something, feel free to open a PR or issue.

License

MIT