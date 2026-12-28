### chore(video): use `then_some` for the frame-rate parse

- Clippy 1.101 rejects `bool::then(|| ...)` here as an unnecessary lazy closure; the division is a plain float op, so `then_some` says the same thing.
