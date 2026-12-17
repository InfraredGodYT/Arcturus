# Arcturus
A simple, statically typed language with Luau-style syntax, ARC memory management, and first-class Rust interop.

> **Status:** Early development. The language is being designed and nothing is usable yet. Everything is currently subject to change.

## Goals

- **Familiar syntax:** If you know Lua or Luau, you can read Arcturus.
- **Static types & light annotations:** Bidirectional type inference means you write types where they help and skip them where they don't.
- **ARC memory management:** Deterministic cleanup with no garbage collector pauses, including explicit weak references for breaking cycles.
- **Real multithreading:** Safe shared-memory concurrency, not just coroutines.
- **Batteries included:** A standard library that covers everyday tasks out of the box.
- **Standalone or embedded:** Run scripts with the `arct` command, or embed Arcturus in a Rust application.

## Example

```luau
struct Vec2
    x: number
    y: number
end

class Player
    name: string
    position: Vec2
    health: number
end

local function damage(target: Player, amount: number): number
    target.health -= amount -- class: changes the caller's object
    return target.health
end

const hero = Player({name = "Foo", position = Vec2({x = 0, y = 0}), health = 100})
local remaining = damage(hero, 25) -- inferred as number

local spot = hero.position -- struct: spot is a copy
spot.x = 10 -- hero.position.x is still 0

print(`{hero.name} has {remaining} health left!`) -- Foo has 75 health left!
```

## Planned usage

```sh
arct run main.arct     # run a script
arct repl              # interactive REPL
arct build --release   # compile to a native binary
```

## License

Arcturus is dual-licensed under either of

MIT License
Apache License, Version 2.0

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in Arcturus by you, as defined in the Apache-2.0 license, shall be dual-licensed as above, without any additional terms or conditions.
