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
