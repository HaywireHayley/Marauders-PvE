# Native helpers: what each export does

[native/README.md](../../native/README.md) covers the build. This page lists what each DLL export gives the Lua side,
so you can find an existing helper before writing a new one. Call one with
`package.loadlib(PROJECT .. "native/<dll>", "<export>")`. Each export is a Lua C function that takes integers only (see
[ENGINE_LAYOUT.md](ENGINE_LAYOUT.md#calling-lua-from-a-dll-without-a-lua-api)).

## pvefast.dll (Rust, `native/pvefast/`, #664)

| Export | Arguments → results | Used by |
| --- | --- | --- |
| `pve_count` | class FName comparison index → count, fingerprint of the live set | census.lua: skips `FindAllOf` when a class has no instances or hasn't changed |
| `pve_bot_read` | bot, mesh, 4 property offsets → vx, vy, x, y (x100), anim instance address | bots.lua animate |
| `pve_anim_write` | mesh, oRate, rate x10000, movement, oWalk, walk x100 (−1 = leave as is) → 1 | bots.lua animate |

Build it with `sh native/build.sh pvefast`. You need Rust with the `x86_64-pc-windows-gnu` target and the same MinGW.
The DLL is committed, and CI doesn't build Rust yet.

## pvepatch.dll (C)

| Export | What it does |
| --- | --- |
| `pve_bodies`, `pve_bodies_reset` | Keep dead bots' bodies |
| `pve_bp_jump`, `pve_bp_stub_return` | Patch Blueprint bytecode in memory |
| `pve_roll_kit`, `pve_add_item` | Give a bot a kit through the game's own kit step, and add items to its inventory |
| `pve_loose_assets`, `pve_load` | Load loose cooked files (see [PAKS.md](PAKS.md)) |
| `pve_root` | Add an object to the GC root set |
| `pve_stash_rows`, `pve_keep_worn`, `pve_array_grow` | Stash and inventory helpers |
| `pve_shop_add`, `pve_shop_price` | Trader stock |
| `pve_hit_init`, `pve_hit_capsule` | Hit zones |
| `pve_alive` | The object liveness check |
| `pve_bot_read` | The older C version of the pvefast export (fallback) |

The header comment above each export in `pvepatch.c` gives its arguments and why it exists.
