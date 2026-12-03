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
pub struct Counted {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Counted {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<Counted> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Counted {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Counted as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Counted> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Counted {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Counted as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Counted> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Counted {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<Counted>>,)) {
        let o = (o.as_ptr() as *const Counted);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Counted {}
impl ConvertibleToUnsafe<Counted> for LvalueRefUnsafe<Const<Counted>> {}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, MoveAssignableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct NonConst {
    pub mark: i32,
}
impl ConstructibleFromUnsafe<()> for NonConst {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).mark).write(0);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<NonConst>,)> for NonConst {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<NonConst>,)) {
        let o = (o.as_ptr() as *mut NonConst);
        (&raw mut (*this).mark).write((((*o).mark) + (1)));
    }
}
impl ConvertibleToUnsafe<NonConst> for LvalueRefUnsafe<NonConst> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<NonConst>>,)> for NonConst {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<NonConst>>,)) {
        let o = (o.as_ptr() as *const NonConst);
        (&raw mut (*this).mark).write((((*o).mark) + (10)));
    }
}
impl ConvertibleToUnsafe<NonConst> for LvalueRefUnsafe<Const<NonConst>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<NonConst>,)> for NonConst {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<NonConst>,)) {
        unsafe {
            <NonConst as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<NonConst>>,)>>::constructor(
                this,
                (src.into(),),
            )
        }
    }
}
impl ConvertibleToUnsafe<NonConst> for RvalueRefUnsafe<NonConst> {}
impl Default for NonConst {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NonConst = <NonConst>::zero_init();
                <NonConst as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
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
pub struct Ignored {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Ignored {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<Ignored> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Ignored {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Ignored as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Ignored> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Ignored {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Ignored as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Ignored> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Ignored {
    unsafe fn constructor(this: *mut Self, (_a0,): (LvalueRefUnsafe<Const<Ignored>>,)) {
        let _a0 = (_a0.as_ptr() as *const Ignored);
        (&raw mut (*this).v).write(-1_i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Ignored {}
impl ConvertibleToUnsafe<Ignored> for LvalueRefUnsafe<Const<Ignored>> {}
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
pub struct Holder {
    pub c: Counted,
    pub arr: [Counted; 2],
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MemberwiseUnsafe, Default,
)]
#[memberwise(move_constructor)]
pub struct Box_int_ {
    pub val: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for Box_int_ {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).val).write(v);
    }
}
impl ConvertibleToUnsafe<Box_int_> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Box_int_ {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Box_int_ as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Box_int_> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Box_int_ {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Box_int_ as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Box_int_> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Box_int_ {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<Box_int_>>,)) {
        let o = (o.as_ptr() as *const Box_int_);
        (&raw mut (*this).val).write((*o).val);
    }
}
impl CopyConstructibleUnsafe for Box_int_ {}
impl ConvertibleToUnsafe<Box_int_> for LvalueRefUnsafe<Const<Box_int_>> {}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MemberwiseUnsafe, Default,
)]
#[memberwise(copy_constructor, move_constructor)]
pub struct Owner {
    pub box_: Box_int_,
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
pub struct OutOfLine {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for OutOfLine {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<OutOfLine> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for OutOfLine {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <OutOfLine as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<OutOfLine> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for OutOfLine {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <OutOfLine as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<OutOfLine> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for OutOfLine {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<OutOfLine>>,)) {
        let o = (o.as_ptr() as *const OutOfLine);
        (&raw mut (*this).v).write((((*o).v) + (100)));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for OutOfLine {}
impl ConvertibleToUnsafe<OutOfLine> for LvalueRefUnsafe<Const<OutOfLine>> {}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct Tracked {
    pub copied_from: i32,
}
impl ConstructibleFromUnsafe<()> for Tracked {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).copied_from).write(0);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Tracked {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<Tracked>>,)) {
        let o = (o.as_ptr() as *const Tracked);
        (&raw mut (*this).copied_from).write(0);
        (*(&raw const (*o).copied_from).cast_mut()).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Tracked {}
impl ConvertibleToUnsafe<Tracked> for LvalueRefUnsafe<Const<Tracked>> {}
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
pub unsafe fn by_value_2(c: *mut Counted) -> i32 {
    return (*c).v;
}
pub unsafe fn make_3(__return: *mut Counted, mut v: i32) {
    object_unsafe!(c, Counted, (i32,), (v,));
    ConvertibleToUnsafe::convert(<LvalueRefUnsafe<Const<Counted>>>::bind(&c), __return);
    return;
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct SelfPtr {
    pub self_: *mut SelfPtr,
}
impl ConstructibleFromUnsafe<()> for SelfPtr {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).self_).write(this);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for SelfPtr {
    unsafe fn constructor(this: *mut Self, (_a0,): (LvalueRefUnsafe<Const<SelfPtr>>,)) {
        let _a0 = (_a0.as_ptr() as *const SelfPtr);
        (&raw mut (*this).self_).write(this);
    }
}
impl CopyConstructibleUnsafe for SelfPtr {}
impl ConvertibleToUnsafe<SelfPtr> for LvalueRefUnsafe<Const<SelfPtr>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for SelfPtr {
    unsafe fn constructor(this: *mut Self, (_a0,): (RvalueRefUnsafe<SelfPtr>,)) {
        let _a0 = (_a0.as_ptr() as *mut SelfPtr);
        (&raw mut (*this).self_).write(this);
    }
}
impl MoveConstructibleUnsafe for SelfPtr {}
impl ConvertibleToUnsafe<SelfPtr> for RvalueRefUnsafe<SelfPtr> {}
impl Default for SelfPtr {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SelfPtr = <SelfPtr>::zero_init();
                <SelfPtr as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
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
)]
pub struct EmptyBase {}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct Derived {
    pub c: Counted,
}
impl ConstructibleFromUnsafe<()> for Derived {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <Counted as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut (*this).c, (20,));
    }
}
impl Default for Derived {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Derived = <Derived>::zero_init();
                <Derived as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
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
    object_unsafe!(a, Counted, (i32,), (1,));
    object_unsafe!(b, Counted, LvalueRefUnsafe::bind(&a));
    object_unsafe!(c, Counted = <LvalueRefUnsafe<Const<Counted>>>::bind(&a));
    object_unsafe!(d, Counted, LvalueRefUnsafe::bind(&a));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (3)));
    assert!((((b.v) == (1)) && ((c.v) == (1))) && ((d.v) == (1)));
    assert!(
        ((unsafe {
            let mut _c: Counted = <Counted>::zero_init();
            <Counted as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Counted>>,)>>::constructor(
                &raw mut _c,
                (LvalueRefUnsafe::bind(&a),),
            );
            by_value_2(&mut _c)
        }) == (1))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (4)));
    object_unsafe!(e, Counted, |e| (unsafe { make_3(e, 5,) }));
    assert!(((e.v) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    object_unsafe!(f, Counted, (i32,), (6,));
    assert!(((f.v) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (5)));
    object_unsafe!(g, Counted, (i32,), (7,));
    object_unsafe!(h, Counted = <LvalueRefUnsafe<Const<Counted>>>::bind(&g));
    assert!(((h.v) == (7)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (6)));
    let mut hold: Holder = Holder {
        c: {
            let mut __v: Counted = <Counted>::zero_init();
            <Counted as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (8,));
            __v
        },
        arr: [
            {
                let mut __v: Counted = <Counted>::zero_init();
                <Counted as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (9,));
                __v
            },
            {
                let mut __v: Counted = <Counted>::zero_init();
                <Counted as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (10,));
                __v
            },
        ],
    };
    object_unsafe!(
        hold2,
        Holder = <LvalueRefUnsafe<Const<Holder>>>::bind(&hold)
    );
    assert!(
        (((hold2.c.v) == (8)) && ((hold2.arr[(0) as usize].v) == (9)))
            && ((hold2.arr[(1) as usize].v) == (10))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (9)));
    let mut vec_: Vec<Counted> = Vec::new();
    vec_.push_copied(&mut a);
    assert!(((vec_[(0_usize)].v) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (10)));
    object_unsafe!(i1, Ignored, (i32,), (1,));
    object_unsafe!(i2, Ignored, LvalueRefUnsafe::bind(&i1));
    assert!(((i1.v) == (1)) && ((i2.v) == (-1_i32)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (11)));
    let mut o: Owner = Owner {
        box_: {
            let mut __v: Box_int_ = <Box_int_>::zero_init();
            <Box_int_ as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (3,));
            __v
        },
    };
    object_unsafe!(o2, Owner = <RvalueRefUnsafe<Owner>>::bind(&mut o));
    assert!(((o2.box_.val) == (3)));
    object_unsafe!(ol1, OutOfLine, (i32,), (5,));
    object_unsafe!(ol2, OutOfLine, LvalueRefUnsafe::bind(&ol1));
    assert!(((ol2.v) == (105)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == (12)));
    object_unsafe!(n, NonConst);
    object_unsafe!(
        n1,
        NonConst,
        (LvalueRefUnsafe<NonConst>,),
        (LvalueRefUnsafe::bind(&mut n),)
    );
    object_unsafe!(cn, NonConst);
    object_unsafe!(
        n2,
        NonConst,
        (LvalueRefUnsafe<Const<NonConst>>,),
        (LvalueRefUnsafe::bind(&cn),)
    );
    assert!(((n1.mark) == (1)));
    assert!(((n2.mark) == (10)));
    object_unsafe!(t1, Tracked);
    object_unsafe!(t2, Tracked, LvalueRefUnsafe::bind(&t1));
    assign_unsafe!(t2 = t1);
    assert!(((t1.copied_from) == (2)));
    object_unsafe!(ct, Tracked);
    object_unsafe!(t3, Tracked, LvalueRefUnsafe::bind(&ct));
    (unsafe { touch_1((&ct as *const Tracked)) });
    assert!(((ct.copied_from) == (2)));
    let mut before: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0));
    object_unsafe!(der, Derived);
    object_unsafe!(
        der2,
        Derived = <LvalueRefUnsafe<Const<Derived>>>::bind(&der)
    );
    assert!(
        ((der2.c.v) == (20))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_0)) == ((before) + (1)))
    );
    let mut range: Vec<Counted> = {
        let mut __tmp_0 = { vec_.begin() };
        let mut __tmp_1 = { vec_.end() };
        let mut __v: Vec<Counted> = Vec::new();
        let mut __it = (__tmp_0).clone();
        while WeaklyEqualityComparableWithUnsafe::not_equal(&__it, &__tmp_1) {
            __v.push(ZeroInitializationUnsafe::zero_init());
            ConstructibleFromUnsafe::constructor(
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
        let mut __tmp_3: SelfPtr = <SelfPtr>::zero_init();
        match (({
            <SelfPtr as ConstructibleFromUnsafe<()>>::constructor(&raw mut __tmp_3, ());
            &mut __tmp_3
        } as *mut SelfPtr),)
        {
            (__tmp_2,) => selfs.push_moved(__tmp_2),
        }
    };
    object_unsafe!(self_src, SelfPtr);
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
        let mut __tmp_5: Counted = <Counted>::zero_init();
        match (({
            <Counted as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __tmp_5, (30,));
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
