# FAQ

**Can Optipus make an existing AAA game run faster on my PC?**
No. Optipus is an engine for making games. It cannot be added to a game that is already
released, and it does not modify or inject into other software.

**Can I make a game with it today?**
Not a complete one: there is no renderer yet. You can use its culling, batching and caching in
your own engine or renderer today. The first renderer is planned for 0.2.

**Why not contribute to Bevy, Godot or another engine instead?**
Those are general-purpose engines. Optipus explores what an engine looks like when low-end
hardware is the main constraint from day one. Its crates are deliberately independent, so other
engines can reuse them.

**Why no dependencies?**
Fast builds, trivial audits, a simple C library to ship, and no transitive supply-chain risk in
code that runs every frame. Optional integrations (glam, wgpu…) may come as separate crates.

**Why is the C API only for culling?**
It is the first stage to stabilise. Extending it to batching and caching is tracked on the
roadmap (0.3).

**Is it fast?**
The `city` example prints real measurements for your machine. The repository makes no claim
beyond what that benchmark shows.

**Which license should I credit?**
Either MIT or Apache-2.0, your choice. Keep the copyright notice of the one you choose.

**Can I write issues in French?**
Yes. English is preferred for code and documentation so more people can read them.
