extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut assigns_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy)]
#[constructor(constructor_1, i32, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<Partial >>)]
pub struct Partial {
    pub v: i32,
    pub keep: i32,
}
impl Partial {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32, mut keep: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).keep).write(keep);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<Partial>>) {
        let o = (o.as_ptr() as *const Partial);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).keep).write((*o).keep);
    }
}
impl CopyAssignableUnsafe for Partial {
    unsafe fn copy_assign(this: *mut Self, o: LvalueRefUnsafe<Const<Partial>>) -> *mut Partial {
        let o = (o.as_ptr() as *const Partial);
        if (((this).cast_const()) == (o)) {
            return &mut (*this);
        }
        (*this).v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)).prefix_inc();
        return &mut (*this);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy)]
#[constructor(constructor_1)]
pub struct NonConstAssign {
    pub mark: i32,
}
impl NonConstAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mark).write(0);
    }
    pub unsafe fn operator_assign_2(
        this: *mut Self,
        o: *mut NonConstAssign,
    ) -> *mut NonConstAssign {
        (*this).mark = (((*o).mark) + (1));
        return &mut (*this);
    }
    pub unsafe fn operator_assign_3(
        this: *mut Self,
        o: *const NonConstAssign,
    ) -> *mut NonConstAssign {
        (*this).mark = (((*o).mark) + (10));
        return &mut (*this);
    }
}
impl Default for NonConstAssign {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NonConstAssign = ZeroInitializationUnsafe::zero_init();
                NonConstAssign::constructor_1(&raw mut __v);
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
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy)]
#[constructor(constructor_1)]
pub struct RefQualified {
    pub mark: i32,
}
impl RefQualified {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mark).write(0);
    }
}
impl CopyAssignableUnsafe for RefQualified {
    unsafe fn copy_assign(
        this: *mut Self,
        o: LvalueRefUnsafe<Const<RefQualified>>,
    ) -> *mut RefQualified {
        let o = (o.as_ptr() as *const RefQualified);
        (*this).mark = (((*o).mark) + (1));
        return &mut (*this);
    }
}
impl Default for RefQualified {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RefQualified = ZeroInitializationUnsafe::zero_init();
                RefQualified::constructor_1(&raw mut __v);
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
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct Holder {
    pub p: Partial,
    pub arr: [Partial; 2],
}
impl Holder {}
pub static mut copies_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
#[constructor(constructor_2, LvalueRefUnsafe<Const<CopyCounted >>)]
pub struct CopyCounted {
    pub v: i32,
}
impl CopyCounted {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<CopyCounted>>) {
        let o = (o.as_ptr() as *const CopyCounted);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)).prefix_inc();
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
pub struct HasCopyCounted {
    pub c: CopyCounted,
    pub arr: [CopyCounted; 2],
}
impl HasCopyCounted {}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy)]
#[constructor(constructor_1)]
pub struct ExplicitOperatorCall {
    pub w: Vec<i32>,
}
impl ExplicitOperatorCall {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).w).write(Vec::new());
    }
}
impl CopyAssignableUnsafe for ExplicitOperatorCall {
    unsafe fn copy_assign(
        this: *mut Self,
        o: LvalueRefUnsafe<Const<ExplicitOperatorCall>>,
    ) -> *mut ExplicitOperatorCall {
        let o = (o.as_ptr() as *const ExplicitOperatorCall);
        {
            CopyAssignableUnsafe::copy_assign(&raw mut (*this).w, LvalueRefUnsafe::bind(&(*o).w));
        };
        return &mut (*this);
    }
}
pub static mut swap_copies_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<Swapped >>)]
pub struct Swapped {
    pub v: i32,
}
impl Swapped {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRefUnsafe<Const<Swapped>>) {
        let o = (o.as_ptr() as *const Swapped);
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut swap_copies_2)).prefix_inc();
    }
    pub unsafe fn copy_assign(this: *mut Self, o: ParameterObjectUnsafe<Swapped>) -> *mut Swapped {
        let o = (o.as_ptr() as *mut Swapped);
        let mut t: i32 = (*this).v;
        (*this).v = (*o).v;
        (*o).v = t;
        return &mut (*this);
    }
}
impl CopyAssignableUnsafe for Swapped {
    unsafe fn copy_assign(this: *mut Self, src: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        object_unsafe!(
            __o,
            Swapped,
            LvalueRefUnsafe::bind((src.as_ptr() as *const Swapped))
        );
        Swapped::copy_assign(this, ParameterObjectUnsafe::bind(&raw mut __o));
        this
    }
}
impl MoveAssignableUnsafe for Swapped {
    unsafe fn move_assign(this: *mut Self, src: RvalueRefUnsafe<Self>) -> *mut Self {
        object_unsafe!(
            __o,
            Swapped,
            RvalueRefUnsafe::bind((src.as_ptr() as *mut Swapped))
        );
        Swapped::copy_assign(this, ParameterObjectUnsafe::bind(&raw mut __o));
        this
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
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
pub struct HoldsSwapped {
    pub s: Swapped,
}
impl HoldsSwapped {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
    ConversionsUnsafe,
)]
#[conversions(copy)]
#[constructor(constructor_1)]
pub struct VoidAssign {
    pub x: i32,
}
impl VoidAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x).write(0);
    }
    pub unsafe fn copy_assign(this: *mut Self, o: *const VoidAssign) {
        (*this).x = (((*o).x) + (5));
    }
}
impl CopyAssignableUnsafe for VoidAssign {
    unsafe fn copy_assign(this: *mut Self, src: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        VoidAssign::copy_assign(this, (src.as_ptr() as *const VoidAssign));
        this
    }
}
impl MoveAssignableUnsafe for VoidAssign {
    unsafe fn move_assign(this: *mut Self, src: RvalueRefUnsafe<Self>) -> *mut Self {
        VoidAssign::copy_assign(this, (src.as_ptr() as *mut VoidAssign));
        this
    }
}
impl Default for VoidAssign {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VoidAssign = ZeroInitializationUnsafe::zero_init();
                VoidAssign::constructor_1(&raw mut __v);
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
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct HoldsVoidAssign {
    pub v: VoidAssign,
}
impl HoldsVoidAssign {
    pub unsafe fn constructor_1(this: *mut Self) {
        VoidAssign::constructor_1(&raw mut (*this).v);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, Partial::constructor_1(1, 100));
    object_unsafe!(b, Partial::constructor_1(2, 200));
    object_unsafe!(c, Partial::constructor_1(3, 300));
    assign_unsafe!(a = b);
    assert!(((a.v) == (2)) && ((a.keep) == (100)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (1)));
    assign_unsafe!(c = (*assign_unsafe!(a = b)));
    assert!(((c.v) == (2)) && ((c.keep) == (300)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (3)));
    (unsafe {
        let _o: *const Partial = &a;
        assign_unsafe!(a = *_o)
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (3)));
    (unsafe {
        let mut _o: Partial = ZeroInitializationUnsafe::zero_init();
        Partial::constructor_1(&raw mut _o, 9, 900);
        assign_unsafe!(a = _o)
    });
    assert!(((a.v) == (9)) && ((a.keep) == (100)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (4)));
    let ra: *mut Partial = &mut a;
    assign_unsafe!((*ra) = c);
    assert!(((a.v) == (2)));
    let mut pa: *mut Partial = (&mut a as *mut Partial);
    assign_unsafe!((*pa) = b);
    assert!(((a.v) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (6)));
    let mut h: Holder = Holder {
        p: {
            let mut __v: Partial = ZeroInitializationUnsafe::zero_init();
            Partial::constructor_1(&raw mut __v, 4, 40);
            __v
        },
        arr: [
            {
                let mut __v: Partial = ZeroInitializationUnsafe::zero_init();
                Partial::constructor_1(&raw mut __v, 5, 50);
                __v
            },
            {
                let mut __v: Partial = ZeroInitializationUnsafe::zero_init();
                Partial::constructor_1(&raw mut __v, 6, 60);
                __v
            },
        ],
    };
    assign_unsafe!(h.p = b);
    assign_unsafe!(h.arr[(1) as usize] = c);
    assert!(((h.p.v) == (2)) && ((h.p.keep) == (40)));
    assert!(((h.arr[(1) as usize].v) == (2)) && ((h.arr[(1) as usize].keep) == (60)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (8)));
    object_unsafe!(n, NonConstAssign::constructor_1());
    object_unsafe!(n1, NonConstAssign::constructor_1());
    object_unsafe!(n2, NonConstAssign::constructor_1());
    object_unsafe!(cn, NonConstAssign::constructor_1());
    (unsafe { NonConstAssign::operator_assign_2(&raw mut n1, &mut n) });
    (unsafe { NonConstAssign::operator_assign_3(&raw mut n2, &cn) });
    assert!(((n1.mark) == (1)));
    assert!(((n2.mark) == (10)));
    object_unsafe!(r, RefQualified::constructor_1());
    object_unsafe!(r1, RefQualified::constructor_1());
    assign_unsafe!(r1 = r);
    assert!(((r1.mark) == (1)));
    let mut h2: Holder = Holder {
        p: {
            let mut __v: Partial = ZeroInitializationUnsafe::zero_init();
            Partial::constructor_1(&raw mut __v, 7, 70);
            __v
        },
        arr: [
            {
                let mut __v: Partial = ZeroInitializationUnsafe::zero_init();
                Partial::constructor_1(&raw mut __v, 8, 80);
                __v
            },
            {
                let mut __v: Partial = ZeroInitializationUnsafe::zero_init();
                Partial::constructor_1(&raw mut __v, 9, 90);
                __v
            },
        ],
    };
    assign_unsafe!(h2 = h);
    assert!(((h2.p.v) == (2)) && ((h2.p.keep) == (70)));
    assert!(((h2.arr[(1) as usize].v) == (2)) && ((h2.arr[(1) as usize].keep) == (90)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (11)));
    object_unsafe!(cc1, CopyCounted::constructor_1(1));
    object_unsafe!(cc2, CopyCounted::constructor_1(2));
    assign_unsafe!(cc1 = cc2);
    assert!(((cc1.v) == (2)));
    let mut hc1: HasCopyCounted = HasCopyCounted {
        c: {
            let mut __v: CopyCounted = ZeroInitializationUnsafe::zero_init();
            CopyCounted::constructor_1(&raw mut __v, 1);
            __v
        },
        arr: [
            {
                let mut __v: CopyCounted = ZeroInitializationUnsafe::zero_init();
                CopyCounted::constructor_1(&raw mut __v, 2);
                __v
            },
            {
                let mut __v: CopyCounted = ZeroInitializationUnsafe::zero_init();
                CopyCounted::constructor_1(&raw mut __v, 3);
                __v
            },
        ],
    };
    let mut hc2: HasCopyCounted = HasCopyCounted {
        c: {
            let mut __v: CopyCounted = ZeroInitializationUnsafe::zero_init();
            CopyCounted::constructor_1(&raw mut __v, 4);
            __v
        },
        arr: [
            {
                let mut __v: CopyCounted = ZeroInitializationUnsafe::zero_init();
                CopyCounted::constructor_1(&raw mut __v, 5);
                __v
            },
            {
                let mut __v: CopyCounted = ZeroInitializationUnsafe::zero_init();
                CopyCounted::constructor_1(&raw mut __v, 6);
                __v
            },
        ],
    };
    assign_unsafe!(hc1 = hc2);
    assert!(
        (((hc1.c.v) == (4)) && ((hc1.arr[(0) as usize].v) == (5)))
            && ((hc1.arr[(1) as usize].v) == (6))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)) == (0)));
    object_unsafe!(e1, ExplicitOperatorCall::constructor_1());
    object_unsafe!(e2, ExplicitOperatorCall::constructor_1());
    {
        let mut __tmp_0: i32 = 5;
        e1.w.push_moved(&mut __tmp_0)
    };
    assign_unsafe!(e2 = e1);
    assert!(
        (((e2.w.len()) == (1_usize)) && ((e2.w[(0_usize)]) == (5))) && ((e1.w.len()) == (1_usize))
    );
    object_unsafe!(sw1, Swapped::constructor_1(1));
    object_unsafe!(sw2, Swapped::constructor_1(2));
    (unsafe {
        let mut _o: Swapped = ZeroInitializationUnsafe::zero_init();
        Swapped::constructor_2(&raw mut _o, LvalueRefUnsafe::bind(&sw2));
        Swapped::copy_assign(&raw mut sw1, ParameterObjectUnsafe::bind(&mut _o))
    });
    assert!(
        ((sw1.v) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut swap_copies_2)) == (1))
    );
    let mut hs1: HoldsSwapped = HoldsSwapped {
        s: {
            let mut __v: Swapped = ZeroInitializationUnsafe::zero_init();
            Swapped::constructor_1(&raw mut __v, 3);
            __v
        },
    };
    let mut hs2: HoldsSwapped = HoldsSwapped {
        s: {
            let mut __v: Swapped = ZeroInitializationUnsafe::zero_init();
            Swapped::constructor_1(&raw mut __v, 4);
            __v
        },
    };
    assign_unsafe!(hs1 = hs2);
    assert!(
        ((hs1.s.v) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut swap_copies_2)) == (2))
    );
    object_unsafe!(hv1, HoldsVoidAssign::constructor_1());
    object_unsafe!(hv2, HoldsVoidAssign::constructor_1());
    assign_unsafe!(hv1 = hv2);
    assert!(((hv1.v.x) == (5)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const assigns_0);
    std::cell::LazyCell::force(&*&raw const copies_1);
    std::cell::LazyCell::force(&*&raw const swap_copies_2);
}
