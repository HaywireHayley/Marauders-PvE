//! Safe wrapper over the bridge's C interface.
use std::marker::PhantomData;

use crate::abi::*;

/// A game object, valid only during the event that is running.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obj<'e> {
    ptr: PveObj,
    event: PhantomData<&'e ()>,
}

impl<'e> Obj<'e> {
    pub(crate) fn new(ptr: PveObj) -> Option<Obj<'e>> {
        (ptr != 0).then_some(Obj { ptr, event: PhantomData })
    }

    /// The UObject's address in the game, for reading what no property reaches.
    pub(crate) fn address(self) -> u64 {
        self.ptr as u64
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value<'e> {
    None,
    Obj(Obj<'e>),
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Vec2(f32, f32),
    /// A returned FVector or FRotator.
    Vec3(f32, f32, f32),
    /// An FLinearColor: red, green, blue, alpha.
    Vec4([f32; 4]),
    /// The value of an object's property, copied (structs included).
    Prop(Obj<'e>, &'static str),
}

/// A weak handle to an object, for keeping it between events.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Handle(u64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CallError {
    NoObject,
    NoFunction,
    ArgCount,
    ArgType,
    RetType,
}

pub struct Game {
    api: PveApi,
    /// What each drawing function of a widget was last given (`change`).
    drawn: std::cell::RefCell<std::collections::HashMap<(usize, &'static str), u64>>,
}

/// A number for what a call is given. Every bit of it counts: a plan's pivot is a part of its size, where a twentieth
/// is a hundred units on screen.
fn given(args: &[Value<'_>]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for arg in args {
        std::mem::discriminant(arg).hash(&mut h);
        match arg {
            Value::Obj(o) => o.ptr.hash(&mut h),
            Value::Bool(b) => b.hash(&mut h),
            Value::Int(i) => i.hash(&mut h),
            Value::Float(f) => f.to_bits().hash(&mut h),
            Value::Str(s) => s.hash(&mut h),
            Value::Vec2(x, y) => [*x, *y].map(f32::to_bits).hash(&mut h),
            Value::Vec3(x, y, z) => [*x, *y, *z].map(f32::to_bits).hash(&mut h),
            Value::Vec4(v) => v.map(f32::to_bits).hash(&mut h),
            Value::None | Value::Prop(..) => {}
        }
    }
    h.finish()
}

impl Game {
    /// None if the bridge speaks another version of the interface.
    ///
    /// # Safety
    /// `api` must be null or point at the bridge's `PveApi`, whose functions outlive the mod.
    pub unsafe fn new(api: *const PveApi) -> Option<Game> {
        // the version is read alone first: another version may have another shape
        if api.is_null() || *(api as *const u32) != PVE_ABI_VERSION {
            return None;
        }
        Some(Game { api: *api, drawn: Default::default() })
    }

    pub fn log(&self, line: &str) {
        unsafe { (self.api.log)(PveStr::new(line)) }
    }

    pub fn find<'e>(&'e self, path: &str) -> Option<Obj<'e>> {
        Obj::new(unsafe { (self.api.find_object)(PveStr::new(path)) })
    }

    pub fn call<'e>(&'e self, on: Obj<'e>, function: &str, args: &[Value<'e>]) -> Result<Value<'e>, CallError> {
        // the PveProp records the values point at, then the values
        let props: Vec<PveProp> = args
            .iter()
            .filter_map(|a| match a {
                Value::Prop(obj, path) => Some(PveProp { obj: obj.ptr, path: PveStr::new(path) }),
                _ => None,
            })
            .collect();
        let mut prop = props.iter();
        let args: Vec<PveValue> = args.iter().map(|a| raw(a, &mut prop)).collect();
        let mut ret = nothing();
        // `args` borrows the strings of the caller's values, which live until the call returns
        let code = unsafe { (self.api.call)(on.ptr, PveStr::new(function), args.as_ptr(), args.len(), &mut ret) };
        check(code)?;
        Ok(unsafe { value(&ret) })
    }

    /// A call that draws: not made when the widget was last given the same, for a call costs as much either way.
    /// Only for widgets nothing else sets; `redraw` when they are made anew.
    pub fn change<'e>(&'e self, on: Obj<'e>, function: &'static str, args: &[Value<'e>]) {
        let new = given(args);
        if self.drawn.borrow_mut().insert((on.ptr, function), new) != Some(new) {
            let _ = self.call(on, function, args);
        }
    }

    pub fn redraw(&self) {
        self.drawn.borrow_mut().clear();
    }

    /// As `call`, with the out parameter at `out` (counting the arguments) read back too. Out parameters are passed
    /// as `Value::None`.
    pub fn call_out<'e>(
        &'e self,
        on: Obj<'e>,
        function: &str,
        args: &[Value<'e>],
        out: usize,
    ) -> Result<(Value<'e>, Value<'e>), CallError> {
        let args: Vec<PveValue> = args.iter().map(|a| raw(a, &mut [].iter())).collect();
        let (mut ret, mut written) = (nothing(), nothing());
        let code = unsafe {
            (self.api.call_out)(on.ptr, PveStr::new(function), args.as_ptr(), args.len(), &mut ret, out, &mut written)
        };
        check(code)?;
        Ok(unsafe { (value(&ret), value(&written)) })
    }

    /// The elements of an array: `source` is a property path, else a function whose array is read. `fields` are read
    /// from each element ("" for the element itself), as text; an array among them is joined with commas.
    pub fn list<'e>(&'e self, on: Obj<'e>, source: &str, args: &[Value<'e>], fields: &[&str]) -> Result<Vec<Vec<String>>, CallError> {
        let args: Vec<PveValue> = args.iter().map(|a| raw(a, &mut [].iter())).collect();
        let (mut ret, fields) = (nothing(), fields.join("\n"));
        let code = unsafe {
            (self.api.list)(on.ptr, PveStr::new(source), args.as_ptr(), args.len(), PveStr::new(&fields), &mut ret)
        };
        check(code)?;
        let Value::Str(text) = (unsafe { value(&ret) }) else { return Err(CallError::RetType) };
        let rows = text.split_terminator('\x1e');
        Ok(rows.map(|row| row.split('\x1f').map(str::to_string).collect()).collect())
    }

    pub fn get<'e>(&'e self, on: Obj<'e>, path: &str) -> Result<Value<'e>, CallError> {
        let mut ret = nothing();
        check(unsafe { (self.api.get)(on.ptr, PveStr::new(path), &mut ret) })?;
        Ok(unsafe { value(&ret) })
    }

    pub fn set<'e>(&'e self, on: Obj<'e>, name: &str, new: Value<'e>) -> Result<(), CallError> {
        let props: Vec<PveProp> = match &new {
            Value::Prop(obj, path) => vec![PveProp { obj: obj.ptr, path: PveStr::new(path) }],
            _ => Vec::new(),
        };
        let new = raw(&new, &mut props.iter());
        check(unsafe { (self.api.set)(on.ptr, PveStr::new(name), &new) })
    }

    pub fn name<'e>(&'e self, on: Obj<'e>) -> String {
        let mut ret = nothing();
        if unsafe { (self.api.name)(on.ptr, &mut ret) } != PVE_OK {
            return String::new();
        }
        match unsafe { value(&ret) } {
            Value::Str(s) => s,
            _ => String::new(),
        }
    }

    pub fn keep(&self, obj: Obj<'_>) -> Option<Handle> {
        let handle = unsafe { (self.api.keep)(obj.ptr) };
        (handle != 0).then_some(Handle(handle))
    }

    pub fn resolve<'e>(&'e self, handle: Handle) -> Option<Obj<'e>> {
        Obj::new(unsafe { (self.api.resolve)(handle.0) })
    }

    /// Ask for an event each time `class`'s `function` runs. Only during init.
    /// Every live object of the class. It looks through every object in the game: not for every frame.
    pub fn all_of<'e>(&'e self, class: &str) -> Vec<Obj<'e>> {
        (0..).map_while(|i| Obj::new(unsafe { (self.api.nth)(PveStr::new(class), i) })).collect()
    }

    /// Whether the key (a Windows virtual key code) was just pressed in the game; each press is told once.
    pub fn key(&self, vk: i32) -> bool {
        unsafe { (self.api.key)(vk) != 0 }
    }

    /// Whether the key is down now.
    pub fn held(&self, vk: i32) -> bool {
        unsafe { (self.api.key)(vk | 0x100) != 0 }
    }

    /// The mouse wheel's notches since the last ask, up positive. Asking every frame also keeps the wheel and the right
    /// button's presses from the game.
    pub fn wheel(&self) -> i32 {
        unsafe { (self.api.wheel)() }
    }

    pub fn watch(&self, class: &str, function: &str) -> Option<u32> {
        let id = unsafe { (self.api.watch)(PveStr::new(class), PveStr::new(function)) };
        (id != 0).then_some(id)
    }
}

fn nothing() -> PveValue {
    PveValue { kind: PVE_NONE, pad: 0, v: PveData { i: 0 } }
}

fn check(code: i32) -> Result<(), CallError> {
    match code {
        PVE_OK => Ok(()),
        PVE_NO_OBJECT => Err(CallError::NoObject),
        PVE_NO_FUNCTION => Err(CallError::NoFunction),
        PVE_ARG_COUNT => Err(CallError::ArgCount),
        PVE_ARG_TYPE => Err(CallError::ArgType),
        _ => Err(CallError::RetType),
    }
}

/// `props` yields the PveProp record of each `Value::Prop`, in order.
fn raw<'p>(value: &Value, props: &mut impl Iterator<Item = &'p PveProp>) -> PveValue {
    let (kind, v) = match value {
        Value::None => (PVE_NONE, PveData { i: 0 }),
        Value::Obj(o) => (PVE_OBJ, PveData { obj: o.ptr }),
        Value::Bool(b) => (PVE_BOOL, PveData { i: *b as i64 }),
        Value::Int(i) => (PVE_INT, PveData { i: *i }),
        Value::Float(f) => (PVE_FLOAT, PveData { f: *f }),
        Value::Str(s) => (PVE_STR, PveData { str: PveStr::new(s) }),
        Value::Vec2(x, y) => (PVE_VEC2, PveData { i: (x.to_bits() as u64 | (y.to_bits() as u64) << 32) as i64 }),
        Value::Vec3(x, y, z) => (PVE_VEC3, PveData { vec: [*x, *y, *z, 0.0] }),
        Value::Vec4(v) => (PVE_VEC4, PveData { vec: *v }),
        Value::Prop(..) => (PVE_PROP, PveData { prop: props.next().expect("one record per Prop") }),
    };
    PveValue { kind, pad: 0, v }
}

/// # Safety
/// `value.v` must hold what `value.kind` says.
unsafe fn value<'e>(value: &PveValue) -> Value<'e> {
    match value.kind {
        PVE_OBJ => Obj::new(value.v.obj).map_or(Value::None, Value::Obj),
        PVE_BOOL => Value::Bool(value.v.i != 0),
        PVE_INT => Value::Int(value.v.i),
        PVE_FLOAT => Value::Float(value.v.f),
        PVE_STR => Value::Str(value.v.str.text()),
        PVE_VEC2 => Value::Vec2(f32::from_bits(value.v.i as u32), f32::from_bits((value.v.i as u64 >> 32) as u32)),
        PVE_VEC3 => Value::Vec3(value.v.vec[0], value.v.vec[1], value.v.vec[2]),
        _ => Value::None,
    }
}

#[cfg(test)]
pub(crate) mod fake {
    //! A `PveApi` over thread-local state, so the mod's logic runs without the game.
    use crate::abi::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    #[derive(Clone, Debug, PartialEq)]
    pub enum Rec {
        None,
        Obj(usize),
        Bool(bool),
        Int(i64),
        Float(f64),
        Str(String),
        Vec2(f32, f32),
        Vec3(f32, f32, f32),
        Vec4([f32; 4]),
        Prop(usize, String),
        /// What a function with an out parameter gives: the return value, then the parameter.
        Out(Box<Rec>, Box<Rec>),
    }

    type Script = Box<dyn FnMut(usize, &[Rec]) -> Result<Rec, i32>>;

    #[derive(Default)]
    struct Fake {
        objects: HashMap<String, usize>,
        scripts: HashMap<String, Script>,
        calls: Vec<(usize, String, Vec<Rec>)>,
        logs: Vec<String>,
        watches: Vec<(String, String)>,
        names: HashMap<usize, String>,
        props: HashMap<(usize, String), Rec>,
        sets: Vec<(usize, String, Rec)>,
        dead: Vec<usize>,
        kept: Vec<usize>,
        of_class: HashMap<String, Vec<usize>>,
        returned: String, // the string of the last get or name
        looks: usize,
        pressed: Vec<i32>,
        held: Vec<i32>,
        wheel: i32,
    }

    thread_local!(static FAKE: RefCell<Fake> = RefCell::new(Fake::default()));

    pub fn reset() {
        FAKE.with(|f| *f.borrow_mut() = Fake::default());
    }
    pub fn object(path: &str, id: usize) {
        FAKE.with(|f| f.borrow_mut().objects.insert(path.to_string(), id));
    }
    /// What a function answers. A function with no script answers nothing (PVE_NONE).
    pub fn script(function: &str, mut s: impl FnMut(&[Rec]) -> Result<Rec, i32> + 'static) {
        script_on(function, move |_, args| s(args));
    }
    /// The same, told which object the function was called on.
    pub fn script_on(function: &str, s: impl FnMut(usize, &[Rec]) -> Result<Rec, i32> + 'static) {
        FAKE.with(|f| f.borrow_mut().scripts.insert(function.to_string(), Box::new(s)));
    }
    pub fn named(id: usize, name: &str) {
        FAKE.with(|f| f.borrow_mut().names.insert(id, name.to_string()));
    }
    pub fn prop(id: usize, path: &str, value: Rec) {
        FAKE.with(|f| f.borrow_mut().props.insert((id, path.to_string()), value));
    }
    /// What a property holds now.
    pub fn held(id: usize, path: &str) -> Option<Rec> {
        FAKE.with(|f| f.borrow().props.get(&(id, path.to_string())).cloned())
    }
    pub fn sets() -> Vec<(usize, String, Rec)> {
        FAKE.with(|f| f.borrow().sets.clone())
    }
    pub fn of_class(class: &str, ids: &[usize]) {
        FAKE.with(|f| f.borrow_mut().of_class.insert(class.to_string(), ids.to_vec()));
    }
    /// How many times every object was looked through.
    pub fn looks() -> usize {
        FAKE.with(|f| f.borrow().looks)
    }
    pub fn press(vk: i32) {
        FAKE.with(|f| f.borrow_mut().pressed.push(vk));
    }
    pub fn hold(vk: i32, down: bool) {
        FAKE.with(|f| {
            let held = &mut f.borrow_mut().held;
            held.retain(|k| *k != vk);
            if down {
                held.push(vk);
            }
        });
    }
    pub fn roll(notches: i32) {
        FAKE.with(|f| f.borrow_mut().wheel += notches);
    }
    pub fn destroy(id: usize) {
        FAKE.with(|f| f.borrow_mut().dead.push(id));
    }
    pub fn calls() -> Vec<(usize, String, Vec<Rec>)> {
        FAKE.with(|f| f.borrow().calls.clone())
    }
    pub fn logs() -> Vec<String> {
        FAKE.with(|f| f.borrow().logs.clone())
    }
    pub fn watches() -> Vec<(String, String)> {
        FAKE.with(|f| f.borrow().watches.clone())
    }

    unsafe extern "C" fn log(line: PveStr) {
        let line = line.text();
        FAKE.with(|f| f.borrow_mut().logs.push(line));
    }
    unsafe extern "C" fn find_object(path: PveStr) -> PveObj {
        let path = path.text();
        FAKE.with(|f| f.borrow().objects.get(&path).copied().unwrap_or(0))
    }
    unsafe fn rec(v: &PveValue) -> Rec {
        match v.kind {
            PVE_OBJ => Rec::Obj(v.v.obj),
            PVE_BOOL => Rec::Bool(v.v.i != 0),
            PVE_INT => Rec::Int(v.v.i),
            PVE_FLOAT => Rec::Float(v.v.f),
            PVE_STR => Rec::Str(v.v.str.text()),
            PVE_VEC2 => Rec::Vec2(f32::from_bits(v.v.i as u32), f32::from_bits((v.v.i as u64 >> 32) as u32)),
            PVE_VEC3 => Rec::Vec3(v.v.vec[0], v.v.vec[1], v.v.vec[2]),
            PVE_VEC4 => Rec::Vec4(v.v.vec),
            PVE_PROP => Rec::Prop((*v.v.prop).obj, (*v.v.prop).path.text()),
            _ => Rec::None,
        }
    }
    unsafe fn answer(value: Rec, ret: *mut PveValue) {
        let (kind, v) = match value {
            Rec::Obj(o) => (PVE_OBJ, PveData { obj: o }),
            Rec::Bool(b) => (PVE_BOOL, PveData { i: b as i64 }),
            Rec::Int(i) => (PVE_INT, PveData { i }),
            Rec::Float(x) => (PVE_FLOAT, PveData { f: x }),
            Rec::Str(s) => FAKE.with(|f| {
                let mut f = f.borrow_mut();
                f.returned = s;
                (PVE_STR, PveData { str: PveStr::new(&f.returned) })
            }),
            Rec::Vec3(x, y, z) => (PVE_VEC3, PveData { vec: [x, y, z, 0.0] }),
            Rec::Vec2(x, y) => (PVE_VEC2, PveData { i: (x.to_bits() as u64 | (y.to_bits() as u64) << 32) as i64 }),
            Rec::None | Rec::Vec4(..) | Rec::Prop(..) | Rec::Out(..) => (PVE_NONE, PveData { i: 0 }),
        };
        (*ret).kind = kind;
        (*ret).v = v;
    }
    /// Note a call and ask its script; a function with none answers nothing.
    fn run(on: usize, name: String, args: Vec<Rec>) -> Result<Rec, i32> {
        let script = FAKE.with(|f| {
            let mut f = f.borrow_mut();
            f.calls.push((on, name.clone(), args.clone()));
            f.scripts.remove(&name)
        });
        let Some(mut script) = script else { return Ok(Rec::None) };
        let result = script(on, &args);
        FAKE.with(|f| {
            f.borrow_mut().scripts.entry(name).or_insert(script);
        });
        result
    }
    unsafe extern "C" fn call(on: PveObj, function: PveStr, args: *const PveValue, n: usize, ret: *mut PveValue) -> i32 {
        let args: Vec<Rec> = (0..n).map(|i| rec(&*args.add(i))).collect();
        match run(on, function.text(), args) {
            Err(code) => code,
            Ok(value) => {
                answer(value, ret);
                PVE_OK
            }
        }
    }
    unsafe extern "C" fn get(on: PveObj, path: PveStr, ret: *mut PveValue) -> i32 {
        let key = (on, path.text());
        match FAKE.with(|f| f.borrow().props.get(&key).cloned()) {
            Some(value) => {
                answer(value, ret);
                PVE_OK
            }
            None => PVE_NO_FUNCTION,
        }
    }
    unsafe extern "C" fn set(on: PveObj, name: PveStr, value: *const PveValue) -> i32 {
        let (name, value) = (name.text(), rec(&*value));
        FAKE.with(|f| {
            let mut f = f.borrow_mut();
            f.props.insert((on, name.clone()), value.clone());
            f.sets.push((on, name, value));
        });
        PVE_OK
    }
    unsafe extern "C" fn name(on: PveObj, ret: *mut PveValue) -> i32 {
        let name = FAKE.with(|f| f.borrow().names.get(&on).cloned().unwrap_or_default());
        answer(Rec::Str(name), ret);
        PVE_OK
    }
    /// As the bridge's: every keep is a new handle, so two handles of one object are not equal.
    unsafe extern "C" fn keep(on: PveObj) -> u64 {
        FAKE.with(|f| {
            f.borrow_mut().kept.push(on as usize);
            f.borrow().kept.len() as u64
        })
    }
    unsafe extern "C" fn resolve(handle: u64) -> PveObj {
        let id = FAKE.with(|f| f.borrow().kept.get((handle as usize).wrapping_sub(1)).copied().unwrap_or(0));
        FAKE.with(|f| if f.borrow().dead.contains(&id) { 0 } else { id })
    }
    unsafe extern "C" fn nth(class: PveStr, index: usize) -> PveObj {
        let class = class.text();
        if index == 0 {
            FAKE.with(|f| f.borrow_mut().looks += 1);
        }
        FAKE.with(|f| f.borrow().of_class.get(&class).and_then(|all| all.get(index)).copied().unwrap_or(0))
    }
    unsafe extern "C" fn wheel() -> i32 {
        FAKE.with(|f| std::mem::take(&mut f.borrow_mut().wheel))
    }
    unsafe extern "C" fn key(vk: i32) -> i32 {
        FAKE.with(|f| {
            if vk & 0x100 != 0 {
                return f.borrow().held.contains(&(vk & 0xff)) as i32;
            }
            let pressed = &mut f.borrow_mut().pressed;
            pressed.iter().position(|k| *k == vk).map(|i| pressed.remove(i)).is_some() as i32
        })
    }
    unsafe extern "C" fn call_out(
        on: PveObj,
        function: PveStr,
        args: *const PveValue,
        n: usize,
        ret: *mut PveValue,
        _out: usize,
        written: *mut PveValue,
    ) -> i32 {
        let args: Vec<Rec> = (0..n).map(|i| rec(&*args.add(i))).collect();
        let (value, out) = match run(on, function.text(), args) {
            Err(code) => return code,
            Ok(Rec::Out(value, out)) => (*value, *out),
            Ok(value) => (value, Rec::None),
        };
        answer(value, ret);
        answer(out, written);
        PVE_OK
    }
    /// Scripted as "list:<source>", answering the rows as the bridge writes them.
    unsafe extern "C" fn list(
        on: PveObj,
        source: PveStr,
        args: *const PveValue,
        n: usize,
        _fields: PveStr,
        ret: *mut PveValue,
    ) -> i32 {
        let args: Vec<Rec> = (0..n).map(|i| rec(&*args.add(i))).collect();
        match run(on, format!("list:{}", source.text()), args) {
            Err(code) => code,
            Ok(Rec::None) => {
                answer(Rec::Str(String::new()), ret);
                PVE_OK
            }
            Ok(value) => {
                answer(value, ret);
                PVE_OK
            }
        }
    }
    unsafe extern "C" fn watch(class: PveStr, function: PveStr) -> u32 {
        let pair = (class.text(), function.text());
        FAKE.with(|f| {
            let mut f = f.borrow_mut();
            f.watches.push(pair);
            f.watches.len() as u32
        })
    }

    pub static API: PveApi =
        PveApi { version: PVE_ABI_VERSION, log, find_object, call, watch, get, set, name, keep, resolve, nth, call_out, list, key, wheel };
}

#[cfg(test)]
mod tests {
    use super::fake::{self, Rec};
    use super::*;

    fn game() -> Game {
        fake::reset();
        unsafe { Game::new(&fake::API) }.unwrap()
    }

    #[test]
    fn abi_layout_matches_header() {
        assert_eq!(std::mem::size_of::<PveValue>(), 24);
        assert_eq!(std::mem::offset_of!(PveValue, v), 8);
    }

    #[test]
    fn version_1_is_refused() {
        let old = PveApi { version: 1, ..fake::API };
        assert!(unsafe { Game::new(&old) }.is_none());
    }

    #[test]
    fn call_passes_arguments_and_returns_value() {
        let game = game();
        fake::object("/Script/A.Default__B", 7);
        fake::script("F", |_| Ok(Rec::Float(1.5)));
        let on = game.find("/Script/A.Default__B").unwrap();
        let ret = game.call(on, "F", &[Value::Obj(on), Value::Int(0), Value::Str("a b".into())]);
        assert!(matches!(ret, Ok(Value::Float(x)) if x == 1.5));
        assert_eq!(fake::calls(), vec![(7, "F".to_string(), vec![Rec::Obj(7), Rec::Int(0), Rec::Str("a b".into())])]);
        assert!(game.find("/Script/A.Missing").is_none());
    }

    #[test]
    fn a_drawing_call_is_skipped_only_when_it_is_given_the_very_same() {
        let game = game();
        fake::object("x", 1);
        let on = game.find("x").unwrap();
        for pivot in [0.500, 0.501, 0.501, 0.500] {
            game.change(on, "SetRenderTransformPivot", &[Value::Vec2(pivot, pivot)]);
        }
        assert_eq!(fake::calls().len(), 3);
    }

    #[test]
    fn call_error_is_reported() {
        let game = game();
        fake::object("x", 1);
        fake::script("F", |_| Err(PVE_ARG_COUNT));
        let on = game.find("x").unwrap();
        assert!(matches!(game.call(on, "F", &[]), Err(CallError::ArgCount)));
    }

    #[test]
    fn get_reads_a_property() {
        let game = game();
        fake::object("x", 1);
        fake::prop(1, "Slot.Padding.Left", Rec::Float(2.0));
        fake::prop(1, "Txt", Rec::Str("QUIT".into()));
        fake::named(1, "Btn_3");
        let on = game.find("x").unwrap();
        assert_eq!(game.get(on, "Slot.Padding.Left"), Ok(Value::Float(2.0)));
        assert_eq!(game.get(on, "Txt"), Ok(Value::Str("QUIT".into())));
        assert_eq!(game.get(on, "Nope"), Err(CallError::NoFunction));
        assert_eq!(game.name(on), "Btn_3");
    }

    #[test]
    fn set_is_recorded_and_read_back() {
        let game = game();
        fake::object("x", 1);
        let on = game.find("x").unwrap();
        assert_eq!(game.set(on, "WidthToUse", Value::Float(130.0)), Ok(()));
        assert_eq!(fake::sets(), vec![(1, "WidthToUse".to_string(), Rec::Float(130.0))]);
        assert_eq!(game.get(on, "WidthToUse"), Ok(Value::Float(130.0)));
    }

    #[test]
    fn vec2_and_prop_arguments_arrive() {
        let game = game();
        fake::object("x", 1);
        let on = game.find("x").unwrap();
        game.call(on, "F", &[Value::Vec2(1.5, -2.0), Value::Prop(on, "Gap.Size"), Value::Prop(on, "Slot")]).unwrap();
        assert_eq!(
            fake::calls()[0].2,
            vec![Rec::Vec2(1.5, -2.0), Rec::Prop(1, "Gap.Size".into()), Rec::Prop(1, "Slot".into())]
        );
    }

    #[test]
    fn dead_handle_resolves_to_none() {
        let game = game();
        fake::object("x", 1);
        let on = game.find("x").unwrap();
        let handle = game.keep(on).unwrap();
        assert!(game.resolve(handle) == Some(on));
        fake::destroy(1);
        assert!(game.resolve(handle).is_none());
    }
}
