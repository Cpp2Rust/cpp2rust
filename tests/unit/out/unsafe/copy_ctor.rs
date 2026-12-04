extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copies_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<Counted >>)]
pub struct Counted {
    pub v: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<Counted>>) {
        let o = (o.as_ptr() as *const Counted);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRefUnsafe<NonConst >)]
#[constructor(constructor_3, LvalueRefUnsafe<Const<NonConst >>)]
pub struct NonConst {
    pub mark: i32,
}
impl NonConst {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mark).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<NonConst>) {
        let o = (o.as_ptr() as *mut NonConst);
        (&raw mut (*this).mark).write((((*o).mark) + (1)));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRefUnsafe<Const<NonConst>>) {
        let o = (o.as_ptr() as *const NonConst);
        (&raw mut (*this).mark).write((((*o).mark) + (10)));
    }
}
impl Default for NonConst {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NonConst = ZeroInitializationUnsafe::zero_init();
                NonConst::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<Ignored >>)]
pub struct Ignored {
    pub v: i32,
}
impl Ignored {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRefUnsafe<Const<Ignored>>) {
        let _a0 = (_a0.as_ptr() as *const Ignored);
        (&raw mut (*this).v).write(-1_i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Holder {
    pub c: Counted,
    pub arr: [Counted; 2],
}
impl Holder {}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MemberwiseUnsafe, Default,
)]
#[memberwise(move_constructor)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<Box_int_ >>)]
pub struct Box_int_ {
    pub val: i32,
}
impl Box_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).val).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<Box_int_>>) {
        let o = (o.as_ptr() as *const Box_int_);
        (&raw mut (*this).val).write((*o).val);
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MemberwiseUnsafe, Default,
)]
#[memberwise(copy_constructor, move_constructor)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Owner {
    pub box_: Box_int_,
}
impl Owner {}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<OutOfLine >>)]
pub struct OutOfLine {
    pub v: i32,
}
impl OutOfLine {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<OutOfLine>>) {
        let o = (o.as_ptr() as *const OutOfLine);
        (&raw mut (*this).v).write((((*o).v) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl OutOfLine {}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<Tracked >>)]
pub struct Tracked {
    pub copied_from: i32,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).copied_from).write(0);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<Tracked>>) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut (*this).copied_from).write(0);
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
    }
}
impl CopyAssignableUnsafe for Tracked {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRefUnsafe<Const<Tracked>>) -> *mut Tracked {
        let o = (o.as_ptr() as *const Tracked);
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
        return &mut (*this);
    }
}
impl Default for Tracked {
    fn default() -> Self {
        unsafe { Tracked { copied_from: 0 } }
    }
}
pub unsafe fn touch_1(mut t: *const Tracked) {
    (*(&raw const (*t).copied_from).cast_mut()).prefix_inc();
}
pub unsafe fn by_value_2(c: ParameterObjectUnsafe<Counted>) -> i32 {
    let c = (c.as_ptr() as *mut Counted);
    return (*c).v;
}
pub unsafe fn make_3(__return: *mut Counted, mut v: i32) {
    object_unsafe!(c, Counted::constructor_1(v));
    Counted::constructor_2(__return, LvalueRefUnsafe::bind(&c));
    return;
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<SelfPtr >>)]
#[constructor(constructor_3, RvalueRefUnsafe<SelfPtr >)]
pub struct SelfPtr {
    pub self_: *mut SelfPtr,
}
impl SelfPtr {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).self_).write(this);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRefUnsafe<Const<SelfPtr>>) {
        let _a0 = (_a0.as_ptr() as *const SelfPtr);
        (&raw mut (*this).self_).write(this);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRefUnsafe<SelfPtr>) {
        let _a0 = (_a0.as_ptr() as *mut SelfPtr);
        (&raw mut (*this).self_).write(this);
    }
}
impl Default for SelfPtr {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelfPtr = ZeroInitializationUnsafe::zero_init();
                SelfPtr::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct EmptyBase {}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Derived {
    pub c: Counted,
}
impl Derived {
    pub unsafe fn constructor_1(this: *mut Self) {
        Counted::constructor_1(&raw mut (*this).c, 20);
    }
}
impl Default for Derived {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Derived = ZeroInitializationUnsafe::zero_init();
                Derived::constructor_1(&raw mut __v);
                __v
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, Counted::constructor_1(1));
    object_unsafe!(b, Counted::constructor_2(LvalueRefUnsafe::bind(&a)));
    object_unsafe!(c, Counted::constructor_2(LvalueRefUnsafe::bind(&a)));
    object_unsafe!(d, Counted::constructor_2(LvalueRefUnsafe::bind(&a)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (3)));
    assert!((((b.v) == (1)) && ((c.v) == (1))) && ((d.v) == (1)));
    assert!(
        ((unsafe {
            let mut _c: Counted = ZeroInitializationUnsafe::zero_init();
            Counted::constructor_2(&raw mut _c, LvalueRefUnsafe::bind(&a));
            by_value_2(ParameterObjectUnsafe::bind(&mut _c))
        }) == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (4)));
    object_unsafe!(e, Counted, |e| (unsafe { make_3(e, 5,) }));
    assert!(((e.v) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    object_unsafe!(f, Counted::constructor_1(6));
    assert!(((f.v) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    object_unsafe!(g, Counted::constructor_1(7));
    object_unsafe!(h, Counted::constructor_2(LvalueRefUnsafe::bind(&g)));
    assert!(((h.v) == (7)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (6)));
    let mut hold: Holder = Holder {
        c: {
            let mut __v: Counted = ZeroInitializationUnsafe::zero_init();
            Counted::constructor_1(&raw mut __v, 8);
            __v
        },
        arr: [
            {
                let mut __v: Counted = ZeroInitializationUnsafe::zero_init();
                Counted::constructor_1(&raw mut __v, 9);
                __v
            },
            {
                let mut __v: Counted = ZeroInitializationUnsafe::zero_init();
                Counted::constructor_1(&raw mut __v, 10);
                __v
            },
        ],
    };
    object_unsafe!(hold2, Holder, |hold2| {
        <Holder as CopyConstructibleUnsafe>::copy_constructor(hold2, LvalueRefUnsafe::bind(&hold))
    });
    assert!(
        (((hold2.c.v) == (8)) && ((hold2.arr[(0) as usize].v) == (9)))
            && ((hold2.arr[(1) as usize].v) == (10))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (9)));
    let mut vec_: Vec<Counted> = Vec::new();
    vec_.push_copied(&mut a);
    assert!(((vec_[(0_usize)].v) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (10)));
    object_unsafe!(i1, Ignored::constructor_1(1));
    object_unsafe!(i2, Ignored::constructor_2(LvalueRefUnsafe::bind(&i1)));
    assert!(((i1.v) == (1)) && ((i2.v) == (-1_i32)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (11)));
    let mut o: Owner = Owner {
        box_: {
            let mut __v: Box_int_ = ZeroInitializationUnsafe::zero_init();
            Box_int_::constructor_1(&raw mut __v, 3);
            __v
        },
    };
    object_unsafe!(o2, Owner, |o2| {
        <Owner as MoveConstructibleUnsafe>::move_constructor(o2, RvalueRefUnsafe::bind(&mut o))
    });
    assert!(((o2.box_.val) == (3)));
    object_unsafe!(ol1, OutOfLine::constructor_1(5));
    object_unsafe!(ol2, OutOfLine::constructor_2(LvalueRefUnsafe::bind(&ol1)));
    assert!(((ol2.v) == (105)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (12)));
    object_unsafe!(n, NonConst::constructor_1());
    object_unsafe!(n1, NonConst::constructor_2(LvalueRefUnsafe::bind(&mut n)));
    object_unsafe!(cn, NonConst::constructor_1());
    object_unsafe!(n2, NonConst::constructor_3(LvalueRefUnsafe::bind(&cn)));
    assert!(((n1.mark) == (1)));
    assert!(((n2.mark) == (10)));
    object_unsafe!(t1, Tracked::constructor_1());
    object_unsafe!(t2, Tracked::constructor_2(LvalueRefUnsafe::bind(&t1)));
    assign_unsafe!(t2 = t1);
    assert!(((t1.copied_from) == (2)));
    object_unsafe!(ct, Tracked::constructor_1());
    object_unsafe!(t3, Tracked::constructor_2(LvalueRefUnsafe::bind(&ct)));
    (unsafe { touch_1((&ct as *const Tracked)) });
    assert!(((ct.copied_from) == (2)));
    let mut before: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    object_unsafe!(der, Derived::constructor_1());
    object_unsafe!(der2, Derived, |der2| {
        <Derived as CopyConstructibleUnsafe>::copy_constructor(der2, LvalueRefUnsafe::bind(&der))
    });
    assert!(
        ((der2.c.v) == (20))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (1)))
    );
    let mut range: Vec<Counted> = {
        let mut __tmp_0 = { vec_.begin() };
        let mut __tmp_1 = { vec_.end() };
        let mut __v: Vec<Counted> = Vec::new();
        let mut __it = (__tmp_0).clone();
        while ConvertibleToUnsafe::<bool>::convert_value(
            <UnsafeRandomAccessIterator<Counted>>::not_equal(
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Counted>>>::bind(
                    &raw const __it,
                ),
                LvalueRefUnsafe::<Const<UnsafeRandomAccessIterator<Counted>>>::bind(
                    &raw const __tmp_1,
                ),
            ),
        ) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::construct(
                __v.as_mut_ptr().add(__v.len() - 1),
                (LvalueRefUnsafe::<Const<Counted>>::bind(__it.iter_deref()),),
            );
            __it.iter_inc();
        }
        __v
    };
    assert!(
        ((range[(0_usize)].v) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (2)))
    );
    let mut selfs: Vec<SelfPtr> = Vec::new();
    if 2_usize > selfs.capacity() as usize {
        let len_0 = selfs.len();
        selfs.reserve_exact(2_usize - len_0 as usize);
    };
    {
        let mut __tmp_3: SelfPtr = ZeroInitializationUnsafe::zero_init();
        match (({
            SelfPtr::constructor_1(&raw mut __tmp_3);
            &mut __tmp_3
        } as *mut SelfPtr),)
        {
            (__tmp_2,) => selfs.push_moved(__tmp_2),
        }
    };
    object_unsafe!(self_src, SelfPtr::constructor_1());
    selfs.push_copied(&mut self_src);
    assert!(
        ((selfs[(0_usize)].self_) == (&mut selfs[(0_usize)] as *mut SelfPtr))
            && ((selfs[(1_usize)].self_) == (&mut selfs[(1_usize)] as *mut SelfPtr))
    );
    let mut temps: Vec<Counted> = Vec::new();
    if 1_usize > temps.capacity() as usize {
        let len_0 = temps.len();
        temps.reserve_exact(1_usize - len_0 as usize);
    };
    {
        let mut __tmp_5: Counted = ZeroInitializationUnsafe::zero_init();
        match (({
            Counted::constructor_1(&raw mut __tmp_5, 30);
            &mut __tmp_5
        } as *mut Counted),)
        {
            (__tmp_4,) => temps.push_moved(__tmp_4),
        }
    };
    assert!(
        ((temps[(0_usize)].v) == (30))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (3)))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_0);
}
