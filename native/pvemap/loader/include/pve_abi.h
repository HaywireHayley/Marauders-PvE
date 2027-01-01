/* The interface between the C++ bridge (main.dll) and the Rust mod (pve_map.dll). Plain C: no C++ types cross it.
   Mirrored in ../../src/abi.rs. Any change raises PVE_ABI_VERSION. */
#pragma once
#include <stddef.h>
#include <stdint.h>

#define PVE_ABI_VERSION 9u

typedef uintptr_t PveObj; /* 0 = none; valid only during the event that is running */
typedef struct { const char* ptr; size_t len; } PveStr; /* UTF-8, not NUL-terminated */

/* VEC2: two floats packed in v.i, x in the low half. PROP: v.prop names a property whose value is copied, structs
   included. NONE as a call argument leaves that parameter at its default (an empty array). A text property takes and returns STR; byte and enum properties take INT. A soft object property takes STR, the
   asset's path. VEC3: a vector or rotator in v.vec. VEC4 (argument): a linear colour. */
enum { PVE_NONE = 0, PVE_OBJ = 1, PVE_BOOL = 2, PVE_INT = 3, PVE_FLOAT = 4, PVE_STR = 5, PVE_VEC2 = 6, PVE_PROP = 7, PVE_VEC3 = 8, PVE_VEC4 = 9 };
typedef struct { PveObj obj; PveStr path; } PveProp;
typedef struct {
    uint32_t kind;
    uint32_t pad;
    union { PveObj obj; int64_t i; double f; PveStr str; const PveProp* prop; float vec[4]; } v; /* booleans travel in i */
} PveValue;

enum { PVE_OK = 0, PVE_NO_OBJECT = 1, PVE_NO_FUNCTION = 2, PVE_ARG_COUNT = 3, PVE_ARG_TYPE = 4, PVE_RET_TYPE = 5 };

typedef struct {
    uint32_t version;
    void (*log)(PveStr line);
    PveObj (*find_object)(PveStr path);
    int32_t (*call)(PveObj self, PveStr function, const PveValue* args, size_t n, PveValue* ret);
    uint32_t (*watch)(PveStr class_name, PveStr function_name); /* 0 = failed; only during init */
    /* `path` may step through structs and objects ("Slot.Padding.Left"); "@path" alone is the object's full path. A
       returned string lives until the next call */
    int32_t (*get)(PveObj self, PveStr path, PveValue* ret);
    int32_t (*set)(PveObj self, PveStr name, const PveValue* value);
    int32_t (*name)(PveObj self, PveValue* ret);
    uint64_t (*keep)(PveObj self);         /* weak handle, 0 = none */
    PveObj (*resolve)(uint64_t handle);    /* 0 once the object died */
    /* the index-th live object of the named class (subclasses too), 0 past the last; looks through every object */
    PveObj (*nth)(PveStr class_name, size_t index); /* index 0 looks, later ones read what it found */
    /* as `call`, and also reads back argument `out_index`, an out parameter */
    int32_t (*call_out)(PveObj self, PveStr function, const PveValue* args, size_t n, PveValue* ret, size_t out_index,
                        PveValue* out);
    /* The elements of an array: `source` is a property path, else a function whose returned (or first out) array is
       read. `fields` names what to read of each element, one path per line, "" for the element itself. The result (STR)
       has '\x1e' after each element and '\x1f' between fields; an array field is joined with ','; an object is its full path. */
    int32_t (*list)(PveObj self, PveStr source, const PveValue* args, size_t n, PveStr fields, PveValue* ret);
    /* 1 when the key (a Windows virtual key code) has gone down in the game's window since the last ask: ask every frame */
    int32_t (*key)(int32_t vk); /* with 0x100 added: whether it is down now */
    /* the mouse wheel's notches (up is positive) since the last ask. For a short while after each ask the wheel and the
       right button's presses are the asker's: the game does not see them */
    int32_t (*wheel)(void);
} PveApi;

/* exported by pve_map.dll */
typedef int32_t (*PveModInit)(const PveApi* api, PveStr dll_dir); /* 0 = running */
typedef void (*PveModEvent)(uint32_t watch_id, PveObj self);

#ifdef __cplusplus
static_assert(sizeof(PveValue) == 24, "PveValue layout");
#endif
