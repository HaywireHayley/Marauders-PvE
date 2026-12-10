//! pvefast.dll: Rust fast paths for the PvEDirector mod (#664, phase 1).
//!
//! Loaded like pvepatch.dll: `package.loadlib(<project>/native/pvefast.dll, "pve_count")`. UE4SS exports no Lua C API, so
//! (as pvepatch.c does) the Lua stack is read and written directly: Lua 5.4 layout, integers only.
//!
//! Why: FindAllOf walks every object through UE4SS and builds a wrapper for each match (30-130 ms on a space map, the
//! hitches in #664's profile). Lua can't turn an address back into an object, so this can't hand back the objects
//! themselves; it answers the cheap question instead: how many live instances of a class (its subclasses included) are
//! there, and has that set changed? census.lua then skips the FindAllOf when the answer is "none" or "unchanged".
//!
//! Everything here runs on the game thread inside a Lua call, so nothing frees objects while we read. Objects are read
//! only through GUObjectArray's own slots (live by definition there) and their class chain.

use std::ffi::c_void;

// ---- the game (RaidGame-Win64-Shipping, UE 4.26.2): same constants as native/pvepatch.c --------------------------
const OBJECT_CHUNKS: usize = 0x58e_7538; // GUObjectArray's chunk table (RVA)
const OBJECT_NUM: usize = 0x14; // FChunkedFixedUObjectArray.NumElements, from the chunk table pointer's address
const OBJECT_ITEM_SIZE: usize = 24; // FUObjectItem: Object, Flags at +8
const OBJECT_ITEM_FLAGS: usize = 8;
const CHUNK_SHIFT: usize = 16;
const CHUNK_MASK: usize = 0xffff;
const PENDING_KILL: i32 = 1 << 29;
const UNREACHABLE: i32 = 1 << 28;
// UObjectBase
const OBJ_FLAGS: usize = 0x8; // EObjectFlags
const OBJ_INDEX: usize = 0xc; // InternalIndex
const OBJ_CLASS: usize = 0x10; // ClassPrivate
const OBJ_NAME: usize = 0x18; // NamePrivate.ComparisonIndex (u32)
const OBJ_OUTER: usize = 0x20; // OuterPrivate
const RF_CLASS_DEFAULT_OBJECT: u32 = 0x10;
const RF_ARCHETYPE_OBJECT: u32 = 0x20; // templates (a Blueprint's component templates): FindAllOf leaves them out
const TEMPLATE: u32 = RF_CLASS_DEFAULT_OBJECT | RF_ARCHETYPE_OBJECT;
// UStruct (shipping: struct-array IsChildOf, so SuperStruct sits after UField and FStructBaseChain)
const STRUCT_SUPER: usize = 0x40;
const MAX_DEPTH: usize = 64; // class chain guard

// ---- Lua 5.4 stack, as pvepatch.c reads it ----------------------------------------------------------------------
const LUA_TOP: usize = 0x10; // lua_State.top
const LUA_CI: usize = 0x20; // lua_State.ci; its first field is the called function's stack slot
const LUA_SLOT: usize = 16; // sizeof(StackValue): 8-byte value, then the type tag
const LUA_VNUMINT: u8 = 3;

extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}

unsafe fn rd<T: Copy>(p: usize) -> T {
    std::ptr::read_unaligned(p as *const T)
}

/// Integer argument `i` (1-based) of a call that must have exactly `n` arguments, else 0.
unsafe fn int_arg(l: usize, i: usize, n: usize) -> i64 {
    let func: usize = rd(rd::<usize>(l + LUA_CI));
    let top: usize = rd(l + LUA_TOP);
    if (top - func) / LUA_SLOT != n + 1 || rd::<u8>(func + i * LUA_SLOT + 8) != LUA_VNUMINT {
        return 0;
    }
    rd(func + i * LUA_SLOT)
}

unsafe fn push_int(l: usize, v: i64) {
    let top: usize = rd(l + LUA_TOP);
    std::ptr::write_unaligned(top as *mut i64, v);
    std::ptr::write_unaligned((top + 8) as *mut u8, LUA_VNUMINT);
    std::ptr::write_unaligned((l + LUA_TOP) as *mut usize, top + LUA_SLOT);
}

/// True if the class at `cls`, or one of its parents, is named by FName comparison index `name`.
unsafe fn is_a(mut cls: usize, name: u32) -> bool {
    for _ in 0..MAX_DEPTH {
        if cls < 0x10000 {
            return false;
        }
        if rd::<u32>(cls + OBJ_NAME) == name {
            return true;
        }
        cls = rd(cls + STRUCT_SUPER);
    }
    false
}

/// True if one of the object's outers is a class default object or a template (their default subobjects).
unsafe fn in_template(obj: usize) -> bool {
    let mut o: usize = rd(obj + OBJ_OUTER);
    for _ in 0..MAX_DEPTH {
        if o < 0x10000 {
            return false;
        }
        if rd::<u32>(o + OBJ_FLAGS) & TEMPLATE != 0 {
            return true;
        }
        o = rd(o + OBJ_OUTER);
    }
    false
}

/// Live instances (not class default objects) of the class named `name`: (count, fingerprint of the set).
unsafe fn census(name: u32) -> (i64, i64) {
    let base = GetModuleHandleW(std::ptr::null()) as usize;
    let arr = base + OBJECT_CHUNKS;
    let chunks: usize = rd(arr);
    let num: i32 = rd(arr + OBJECT_NUM);
    if chunks == 0 || num <= 0 {
        return (-1, 0);
    }
    let (mut n, mut sig) = (0i64, 0u64);
    for idx in 0..num as usize {
        let chunk: usize = rd(chunks + (idx >> CHUNK_SHIFT) * 8);
        if chunk == 0 {
            continue;
        }
        let item = chunk + (idx & CHUNK_MASK) * OBJECT_ITEM_SIZE;
        let obj: usize = rd(item);
        if obj == 0 || rd::<i32>(item + OBJECT_ITEM_FLAGS) & (PENDING_KILL | UNREACHABLE) != 0 {
            continue;
        }
        if rd::<u32>(obj + OBJ_FLAGS) & TEMPLATE != 0 || in_template(obj) {
            continue;
        }
        if is_a(rd(obj + OBJ_CLASS), name) {
            n += 1;
            // order-independent mix of address and slot: a freed object's slot or address reused changes it
            let mut h = (obj as u64) ^ ((rd::<i32>(obj + OBJ_INDEX) as u64) << 48);
            h ^= h >> 33;
            h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
            h ^= h >> 33;
            sig = sig.wrapping_add(h);
        }
    }
    (n, (sig >> 1) as i64) // kept positive: Lua compares it as a plain integer
}

/// Lua: pve_count(class FName comparison index) -> count, fingerprint. Count -1: the object array isn't there.
/// Takes no object pointer from Lua, so a bad argument can't fault: 0 matches nothing.
#[no_mangle]
pub unsafe extern "C" fn pve_count(l: *mut c_void) -> i32 {
    let l = l as usize;
    let name = int_arg(l, 1, 1);
    if name <= 0 || name > u32::MAX as i64 {
        push_int(l, 0);
        push_int(l, 0);
        return 2;
    }
    let (n, sig) = census(name as u32);
    push_int(l, n);
    push_int(l, sig);
    2
}

// ---- aim (#664 phase 2): the per-bot reads and writes of bots.lua's animate ---------------------------------------
// Replaces pvepatch.c's pve_bot_read (same arguments and results) and adds the two writes animate made through UE4SS
// every call. Pointers from Lua are checked before use: each object must be the one its GUObjectArray slot holds and
// not pending kill, and every field read or written must sit in committed, accessible memory.

#[repr(C)]
struct MemInfo {
    base: usize,
    alloc_base: usize,
    alloc_protect: u32,
    partition: u16,
    size: usize,
    state: u32,
    protect: u32,
    kind: u32,
}
extern "system" {
    fn VirtualQuery(p: *const c_void, info: *mut MemInfo, len: usize) -> usize;
}
const MEM_COMMIT: u32 = 0x1000;
const PAGE_NOACCESS: u32 = 0x01;
const PAGE_GUARD: u32 = 0x100;
const PAGE_READABLE: u32 = 0x02 | 0x04 | 0x08 | 0x20 | 0x40 | 0x80;
const PAGE_WRITABLE: u32 = 0x04 | 0x08 | 0x40 | 0x80;

/// Regions already seen accessible within one call (nothing frees UObject memory inside a Lua call on the game thread).
struct Regions {
    n: usize,
    r: [(usize, usize, bool); 8],
}
impl Regions {
    fn new() -> Self {
        Regions { n: 0, r: [(0, 0, false); 8] }
    }
    unsafe fn ok(&mut self, p: usize, len: usize, write: bool) -> bool {
        let end = p.wrapping_add(len);
        if p < 0x10000 || end < p {
            return false;
        }
        for &(lo, hi, w) in &self.r[..self.n] {
            if p >= lo && end <= hi && (w || !write) {
                return true;
            }
        }
        let mut m: MemInfo = std::mem::zeroed();
        if VirtualQuery(p as *const c_void, &mut m, std::mem::size_of::<MemInfo>()) == 0 || m.state != MEM_COMMIT {
            return false;
        }
        if m.protect & (PAGE_NOACCESS | PAGE_GUARD) != 0 || m.protect & PAGE_READABLE == 0 {
            return false;
        }
        let w = m.protect & PAGE_WRITABLE != 0;
        let (lo, hi) = (m.base, m.base + m.size);
        if end > hi || (write && !w) {
            return false;
        }
        if self.n < self.r.len() {
            self.r[self.n] = (lo, hi, w);
            self.n += 1;
        }
        true
    }
    /// The object at `obj` is live: its GUObjectArray slot holds it and it isn't pending kill or unreachable.
    unsafe fn alive(&mut self, obj: usize) -> bool {
        if obj < 0x10000 || obj & 7 != 0 || !self.ok(obj + OBJ_INDEX, 4, false) {
            return false;
        }
        let idx: i32 = rd(obj + OBJ_INDEX);
        let arr = GetModuleHandleW(std::ptr::null()) as usize + OBJECT_CHUNKS;
        let chunks: usize = rd(arr);
        if chunks == 0 || idx < 0 || idx >= rd::<i32>(arr + OBJECT_NUM) {
            return false;
        }
        let chunk: usize = rd(chunks + (idx as usize >> CHUNK_SHIFT) * 8);
        if chunk == 0 {
            return false;
        }
        let item = chunk + (idx as usize & CHUNK_MASK) * OBJECT_ITEM_SIZE;
        rd::<usize>(item) == obj && rd::<i32>(item + OBJECT_ITEM_FLAGS) & (PENDING_KILL | UNREACHABLE) == 0
    }
}

/// Lua: pve_bot_read(bot, mesh, oRoot, oVelocity, oLocation, oAnim) -> vx, vy, x, y, anim address (cm x 100,
/// integers), or nothing when the bot or its parts aren't live. Offsets come from the engine's reflection (Lua, once).
#[no_mangle]
pub unsafe extern "C" fn pve_bot_read(l: *mut c_void) -> i32 {
    let l = l as usize;
    const N: usize = 6;
    let a: [i64; N] = std::array::from_fn(|i| int_arg(l, i + 1, N));
    let (bot, mesh) = (a[0] as usize, a[1] as usize);
    let (o_root, o_vel, o_loc, o_anim) = (a[2] as usize, a[3] as usize, a[4] as usize, a[5] as usize);
    let mut c = Regions::new();
    if o_root == 0 || o_vel == 0 || o_loc == 0 || o_anim == 0 || !c.alive(bot) || !c.alive(mesh) {
        return 0;
    }
    if !c.ok(bot + o_root, 8, false) {
        return 0;
    }
    let root: usize = rd(bot + o_root);
    if !c.alive(root) || !c.ok(root + o_vel, 12, false) || !c.ok(root + o_loc, 12, false) || !c.ok(mesh + o_anim, 8, false) {
        return 0;
    }
    let v = |o: usize| (rd::<f32>(o) * 100.0) as i64;
    let anim: usize = rd(mesh + o_anim);
    push_int(l, v(root + o_vel));
    push_int(l, v(root + o_vel + 4));
    push_int(l, v(root + o_loc));
    push_int(l, v(root + o_loc + 4));
    push_int(l, if c.alive(anim) { anim as i64 } else { 0 });
    5
}

/// Lua: pve_anim_write(mesh, oRate, rate x 10000, move, oWalk, walk x 100) -> 1 when written, else nothing.
/// SkeletalMeshComponent.GlobalAnimRateScale and CharacterMovementComponent.MaxWalkSpeed, both plain floats; a walk
/// below 0 leaves MaxWalkSpeed alone. These were two UE4SS property writes per bot ~30 times a second.
#[no_mangle]
pub unsafe extern "C" fn pve_anim_write(l: *mut c_void) -> i32 {
    let l = l as usize;
    const N: usize = 6;
    let a: [i64; N] = std::array::from_fn(|i| int_arg(l, i + 1, N));
    let (mesh, o_rate, mv, o_walk) = (a[0] as usize, a[1] as usize, a[3] as usize, a[4] as usize);
    let mut c = Regions::new();
    if o_rate == 0 || !c.alive(mesh) || !c.ok(mesh + o_rate, 4, true) {
        return 0;
    }
    let walk = a[5] >= 0;
    if walk && (o_walk == 0 || !c.alive(mv) || !c.ok(mv + o_walk, 4, true)) {
        return 0;
    }
    std::ptr::write_unaligned((mesh + o_rate) as *mut f32, a[2] as f32 / 10000.0);
    if walk {
        std::ptr::write_unaligned((mv + o_walk) as *mut f32, a[5] as f32 / 100.0);
    }
    push_int(l, 1);
    1
}
