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
)]
pub struct Partial {
    pub v: i32,
    pub keep: i32,
}
impl Partial {
    pub unsafe fn construct(&mut self, mut v: i32, mut keep: i32) {
        (&raw mut self.v).write(v);
        (&raw mut self.keep).write(keep);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Partial {
    unsafe fn constructor(&mut self, (o,): (LvalueRefUnsafe<Const<Partial>>,)) {
        let o = (o.as_ptr() as *const Partial);
        (&raw mut self.v).write((*o).v);
        (&raw mut self.keep).write((*o).keep);
    }
}
impl CopyConstructibleUnsafe for Partial {}
impl CopyAssignableUnsafe for Partial {
    unsafe fn copy_assign(&mut self, o: LvalueRefUnsafe<Const<Partial>>) -> *mut Partial {
        let o = (o.as_ptr() as *const Partial);
        if (((self as *mut Partial).cast_const()) == (o)) {
            return &mut (*(self as *mut Partial));
        }
        self.v = (*o).v;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)).prefix_inc();
        return &mut (*(self as *mut Partial));
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct NonConstAssign {
    pub mark: i32,
}
impl NonConstAssign {
    pub unsafe fn operator_assign_2(&mut self, o: *mut NonConstAssign) -> *mut NonConstAssign {
        self.mark = (((*o).mark) + (1));
        return &mut (*(self as *mut NonConstAssign));
    }
    pub unsafe fn operator_assign_3(&mut self, o: *const NonConstAssign) -> *mut NonConstAssign {
        self.mark = (((*o).mark) + (10));
        return &mut (*(self as *mut NonConstAssign));
    }
}
impl ConstructibleFromUnsafe<()> for NonConstAssign {
    unsafe fn constructor(&mut self, (): ()) {
        (&raw mut self.mark).write(0);
    }
}
impl DefaultConstructibleUnsafe for NonConstAssign {}
impl Default for NonConstAssign {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NonConstAssign = <NonConstAssign>::zero_init();
                <NonConstAssign as ConstructibleFromUnsafe<()>>::constructor(&mut __v, ());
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
)]
pub struct RefQualified {
    pub mark: i32,
}
impl ConstructibleFromUnsafe<()> for RefQualified {
    unsafe fn constructor(&mut self, (): ()) {
        (&raw mut self.mark).write(0);
    }
}
impl DefaultConstructibleUnsafe for RefQualified {}
impl CopyAssignableUnsafe for RefQualified {
    unsafe fn copy_assign(&mut self, o: LvalueRefUnsafe<Const<RefQualified>>) -> *mut RefQualified {
        let o = (o.as_ptr() as *const RefQualified);
        self.mark = (((*o).mark) + (1));
        return &mut (*(self as *mut RefQualified));
    }
}
impl Default for RefQualified {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RefQualified = <RefQualified>::zero_init();
                <RefQualified as ConstructibleFromUnsafe<()>>::constructor(&mut __v, ());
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
pub struct Holder {
    pub p: Partial,
    pub arr: [Partial; 2],
}
pub static mut copies_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct, value)]
pub struct CopyCounted {
    pub v: i32,
}
impl CopyCounted {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CopyCounted {
    unsafe fn constructor(&mut self, (o,): (LvalueRefUnsafe<Const<CopyCounted>>,)) {
        let o = (o.as_ptr() as *const CopyCounted);
        (&raw mut self.v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_1)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for CopyCounted {}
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
pub struct HasCopyCounted {
    pub c: CopyCounted,
    pub arr: [CopyCounted; 2],
}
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
)]
pub struct ExplicitOperatorCall {
    pub w: Vec<i32>,
}
impl CopyAssignableUnsafe for ExplicitOperatorCall {
    unsafe fn copy_assign(
        &mut self,
        o: LvalueRefUnsafe<Const<ExplicitOperatorCall>>,
    ) -> *mut ExplicitOperatorCall {
        let o = (o.as_ptr() as *const ExplicitOperatorCall);
        {
            self.w.copy_assign(LvalueRefUnsafe::bind(&(*o).w));
        };
        return &mut (*(self as *mut ExplicitOperatorCall));
    }
}
impl ConstructibleFromUnsafe<()> for ExplicitOperatorCall {
    unsafe fn constructor(&mut self, (): ()) {
        (&raw mut self.w).write(Vec::new());
    }
}
impl DefaultConstructibleUnsafe for ExplicitOperatorCall {}
pub static mut swap_copies_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultInitializableUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct Swapped {
    pub v: i32,
}
impl Swapped {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.v).write(v);
    }
    pub unsafe fn copy_assign(&mut self, o: *mut Swapped) -> *mut Swapped {
        let mut t: i32 = self.v;
        self.v = (*o).v;
        (*o).v = t;
        return &mut (*(self as *mut Swapped));
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Swapped {
    unsafe fn constructor(&mut self, (o,): (LvalueRefUnsafe<Const<Swapped>>,)) {
        let o = (o.as_ptr() as *const Swapped);
        (&raw mut self.v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut swap_copies_2)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Swapped {}
impl CopyAssignableUnsafe for Swapped {
    unsafe fn copy_assign(&mut self, src: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        object_unsafe!(
            __o,
            Swapped,
            LvalueRefUnsafe::bind((src.as_ptr() as *const Swapped))
        );
        Swapped::copy_assign(&mut *self, &mut __o);
        &mut *self
    }
}
impl MoveAssignableUnsafe for Swapped {
    unsafe fn move_assign(&mut self, src: RvalueRefUnsafe<Self>) -> *mut Self {
        object_unsafe!(
            __o,
            Swapped,
            RvalueRefUnsafe::bind((src.as_ptr() as *mut Swapped))
        );
        Swapped::copy_assign(&mut *self, &mut __o);
        &mut *self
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
pub struct HoldsSwapped {
    pub s: Swapped,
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
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
pub struct VoidAssign {
    pub x: i32,
}
impl VoidAssign {
    pub unsafe fn copy_assign(&mut self, o: *const VoidAssign) {
        self.x = (((*o).x) + (5));
    }
}
impl ConstructibleFromUnsafe<()> for VoidAssign {
    unsafe fn constructor(&mut self, (): ()) {
        (&raw mut self.x).write(0);
    }
}
impl DefaultConstructibleUnsafe for VoidAssign {}
impl CopyAssignableUnsafe for VoidAssign {
    unsafe fn copy_assign(&mut self, src: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        VoidAssign::copy_assign(&mut *self, (src.as_ptr() as *const VoidAssign));
        &mut *self
    }
}
impl MoveAssignableUnsafe for VoidAssign {
    unsafe fn move_assign(&mut self, src: RvalueRefUnsafe<Self>) -> *mut Self {
        VoidAssign::copy_assign(&mut *self, (src.as_ptr() as *mut VoidAssign));
        &mut *self
    }
}
impl Default for VoidAssign {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VoidAssign = <VoidAssign>::zero_init();
                <VoidAssign as ConstructibleFromUnsafe<()>>::constructor(&mut __v, ());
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
pub struct HoldsVoidAssign {
    pub v: VoidAssign,
}
impl ConstructibleFromUnsafe<()> for HoldsVoidAssign {
    unsafe fn constructor(&mut self, (): ()) {
        <VoidAssign as ConstructibleFromUnsafe<()>>::constructor(&mut self.v, ());
    }
}
impl DefaultConstructibleUnsafe for HoldsVoidAssign {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, Partial(1, 100));
    object_unsafe!(b, Partial(2, 200));
    object_unsafe!(c, Partial(3, 300));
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
        let mut _o: Partial = <Partial>::zero_init();
        Partial::construct(&mut _o, 9, 900);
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
            let mut __v: Partial = <Partial>::zero_init();
            Partial::construct(&mut __v, 4, 40);
            __v
        },
        arr: [
            {
                let mut __v: Partial = <Partial>::zero_init();
                Partial::construct(&mut __v, 5, 50);
                __v
            },
            {
                let mut __v: Partial = <Partial>::zero_init();
                Partial::construct(&mut __v, 6, 60);
                __v
            },
        ],
    };
    assign_unsafe!(h.p = b);
    assign_unsafe!(h.arr[(1) as usize] = c);
    assert!(((h.p.v) == (2)) && ((h.p.keep) == (40)));
    assert!(((h.arr[(1) as usize].v) == (2)) && ((h.arr[(1) as usize].keep) == (60)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (8)));
    object_unsafe!(n, NonConstAssign);
    object_unsafe!(n1, NonConstAssign);
    object_unsafe!(n2, NonConstAssign);
    object_unsafe!(cn, NonConstAssign);
    (unsafe { NonConstAssign::operator_assign_2(&mut n1, &mut n) });
    (unsafe { NonConstAssign::operator_assign_3(&mut n2, &cn) });
    assert!(((n1.mark) == (1)));
    assert!(((n2.mark) == (10)));
    object_unsafe!(r, RefQualified);
    object_unsafe!(r1, RefQualified);
    assign_unsafe!(r1 = r);
    assert!(((r1.mark) == (1)));
    let mut h2: Holder = Holder {
        p: {
            let mut __v: Partial = <Partial>::zero_init();
            Partial::construct(&mut __v, 7, 70);
            __v
        },
        arr: [
            {
                let mut __v: Partial = <Partial>::zero_init();
                Partial::construct(&mut __v, 8, 80);
                __v
            },
            {
                let mut __v: Partial = <Partial>::zero_init();
                Partial::construct(&mut __v, 9, 90);
                __v
            },
        ],
    };
    assign_unsafe!(h2 = h);
    assert!(((h2.p.v) == (2)) && ((h2.p.keep) == (70)));
    assert!(((h2.arr[(1) as usize].v) == (2)) && ((h2.arr[(1) as usize].keep) == (90)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut assigns_0)) == (11)));
    object_unsafe!(cc1, CopyCounted(1));
    object_unsafe!(cc2, CopyCounted(2));
    assign_unsafe!(cc1 = cc2);
    assert!(((cc1.v) == (2)));
    let mut hc1: HasCopyCounted = HasCopyCounted {
        c: {
            let mut __v: CopyCounted = <CopyCounted>::zero_init();
            CopyCounted::construct(&mut __v, 1);
            __v
        },
        arr: [
            {
                let mut __v: CopyCounted = <CopyCounted>::zero_init();
                CopyCounted::construct(&mut __v, 2);
                __v
            },
            {
                let mut __v: CopyCounted = <CopyCounted>::zero_init();
                CopyCounted::construct(&mut __v, 3);
                __v
            },
        ],
    };
    let mut hc2: HasCopyCounted = HasCopyCounted {
        c: {
            let mut __v: CopyCounted = <CopyCounted>::zero_init();
            CopyCounted::construct(&mut __v, 4);
            __v
        },
        arr: [
            {
                let mut __v: CopyCounted = <CopyCounted>::zero_init();
                CopyCounted::construct(&mut __v, 5);
                __v
            },
            {
                let mut __v: CopyCounted = <CopyCounted>::zero_init();
                CopyCounted::construct(&mut __v, 6);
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
    object_unsafe!(e1, ExplicitOperatorCall);
    object_unsafe!(e2, ExplicitOperatorCall);
    {
        let mut __tmp_0: i32 = 5;
        e1.w.push_moved(&mut __tmp_0)
    };
    assign_unsafe!(e2 = e1);
    assert!(
        (((e2.w.len()) == (1_usize)) && ((e2.w[(0_usize)]) == (5))) && ((e1.w.len()) == (1_usize))
    );
    object_unsafe!(sw1, Swapped(1));
    object_unsafe!(sw2, Swapped(2));
    (unsafe {
        let mut _o: Swapped = <Swapped>::zero_init();
        <Swapped as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Swapped>>,)>>::constructor(
            &mut _o,
            (LvalueRefUnsafe::bind(&sw2),),
        );
        Swapped::copy_assign(&mut sw1, &mut _o)
    });
    assert!(
        ((sw1.v) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut swap_copies_2)) == (1))
    );
    let mut hs1: HoldsSwapped = HoldsSwapped {
        s: {
            let mut __v: Swapped = <Swapped>::zero_init();
            Swapped::construct(&mut __v, 3);
            __v
        },
    };
    let mut hs2: HoldsSwapped = HoldsSwapped {
        s: {
            let mut __v: Swapped = <Swapped>::zero_init();
            Swapped::construct(&mut __v, 4);
            __v
        },
    };
    assign_unsafe!(hs1 = hs2);
    assert!(
        ((hs1.s.v) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut swap_copies_2)) == (2))
    );
    object_unsafe!(hv1, HoldsVoidAssign);
    object_unsafe!(hv2, HoldsVoidAssign);
    assign_unsafe!(hv1 = hv2);
    assert!(((hv1.v.x) == (5)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const assigns_0);
    std::cell::LazyCell::force(&*&raw const copies_1);
    std::cell::LazyCell::force(&*&raw const swap_copies_2);
}
