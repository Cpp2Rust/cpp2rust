extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static assigns_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Default,
    Conversions,
)]
#[conversions(copy)]
#[constructor(constructor_1, i32, i32)]
#[constructor(constructor_2, LvalueRef<Const<Partial >>)]
#[byte_size(8)]
pub struct Partial {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub keep: i32,
}
impl Partial {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32, mut keep: i32) {
        field!(this, v).write(v);
        field!(this, keep).write(keep);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Partial>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, keep).write(o.with(|__s| __s.keep));
    }
}
impl CopyAssignable for Partial {
    fn copy_assign(this: Ptr<Self>, o: LvalueRef<Const<Partial>>) -> Ptr<Partial> {
        let o = o.as_pointer();
        if (this == (o)) {
            return (this).clone();
        }
        field!(this, v).write(o.with(|__s| __s.v));
        (*assigns_0.with(Value::clone).borrow_mut()).prefix_inc();
        return (this).clone();
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Copyable,
    Conversions,
)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct NonConstAssign {
    #[offset(0)]
    pub mark: i32,
}
impl NonConstAssign {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mark).write(0);
    }
    pub fn operator_assign_2(this: Ptr<Self>, o: Ptr<NonConstAssign>) -> Ptr<NonConstAssign> {
        field!(this, mark).write((o.with(|__s| __s.mark) + 1));
        return (this).clone();
    }
    pub fn operator_assign_3(this: Ptr<Self>, o: Ptr<NonConstAssign>) -> Ptr<NonConstAssign> {
        field!(this, mark).write((o.with(|__s| __s.mark) + 10));
        return (this).clone();
    }
}
impl Default for NonConstAssign {
    fn default() -> Self {
        {
            {
                let __v: Value<NonConstAssign> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                NonConstAssign::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    CopyConstructible,
    Movable,
    Conversions,
)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct RefQualified {
    #[offset(0)]
    pub mark: i32,
}
impl RefQualified {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mark).write(0);
    }
}
impl CopyAssignable for RefQualified {
    fn copy_assign(this: Ptr<Self>, o: LvalueRef<Const<RefQualified>>) -> Ptr<RefQualified> {
        let o = o.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 1));
        return (this).clone();
    }
}
impl Default for RefQualified {
    fn default() -> Self {
        {
            {
                let __v: Value<RefQualified> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                RefQualified::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Swappable,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[byte_size(24)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Partial,
    #[offset(8)]
    #[byte_size(16)]
    #[array_len(2)]
    pub arr: Box<[Partial]>,
}
impl Holder {}
impl Default for Holder {
    fn default() -> Self {
        {
            Holder {
                p: <Partial>::default(),
                arr: (0..2)
                    .map(|_| <Partial>::default())
                    .collect::<Box<[Partial]>>(),
            }
        }
    }
}
thread_local!(
    pub static copies_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<CopyCounted >>)]
#[byte_size(4)]
pub struct CopyCounted {
    #[offset(0)]
    pub v: i32,
}
impl CopyCounted {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<CopyCounted>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Swappable,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[byte_size(12)]
pub struct HasCopyCounted {
    #[offset(0)]
    #[byte_size(4)]
    pub c: CopyCounted,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[CopyCounted]>,
}
impl HasCopyCounted {}
impl Default for HasCopyCounted {
    fn default() -> Self {
        {
            HasCopyCounted {
                c: <CopyCounted>::default(),
                arr: (0..2)
                    .map(|_| <CopyCounted>::default())
                    .collect::<Box<[CopyCounted]>>(),
            }
        }
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    CopyConstructible,
    Movable,
    Default,
    Conversions,
)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct ExplicitOperatorCall {
    #[offset(0)]
    #[byte_size(24)]
    pub w: Vec<i32>,
}
impl ExplicitOperatorCall {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, w).write(Vec::new());
    }
}
impl CopyAssignable for ExplicitOperatorCall {
    fn copy_assign(
        this: Ptr<Self>,
        o: LvalueRef<Const<ExplicitOperatorCall>>,
    ) -> Ptr<ExplicitOperatorCall> {
        let o = o.as_pointer();
        match (field_ref!(o, w).as_pointer(),) {
            (__tmp_0,) => field!(this, w).with_mut(|__b0| {
                (*__b0) = copy_constructed(__tmp_0);
            }),
        };
        return (this).clone();
    }
}
thread_local!(
    pub static swap_copies_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    MoveConstructible,
    Swappable,
    Default,
    Conversions,
)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Swapped >>)]
#[byte_size(4)]
pub struct Swapped {
    #[offset(0)]
    pub v: i32,
}
impl Swapped {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Swapped>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*swap_copies_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn copy_assign(this: Ptr<Self>, o: ParameterObject<Swapped>) -> Ptr<Swapped> {
        let o = o.as_pointer();
        let mut t: i32 = this.with(|__s| __s.v);
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(t);
        return (this).clone();
    }
}
impl CopyAssignable for Swapped {
    fn copy_assign(this: Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self> {
        object!(__o, Swapped, LvalueRef::bind(src.as_pointer()));
        Swapped::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        Ptr::clone(&this.clone())
    }
}
impl MoveAssignable for Swapped {
    fn move_assign(this: Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self> {
        object!(__o, Swapped, RvalueRef::bind(src.as_pointer()));
        Swapped::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        Ptr::clone(&this.clone())
    }
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    Memberwise,
    Swappable,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct HoldsSwapped {
    #[offset(0)]
    #[byte_size(4)]
    pub s: Swapped,
}
impl HoldsSwapped {}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    Conversions,
)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct VoidAssign {
    #[offset(0)]
    pub x: i32,
}
impl VoidAssign {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, x).write(0);
    }
    pub fn copy_assign(this: Ptr<Self>, o: Ptr<VoidAssign>) {
        field!(this, x).write((o.with(|__s| __s.x) + 5));
    }
}
impl CopyAssignable for VoidAssign {
    fn copy_assign(this: Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self> {
        VoidAssign::copy_assign(this.clone(), src.as_pointer());
        Ptr::clone(&this.clone())
    }
}
impl MoveAssignable for VoidAssign {
    fn move_assign(this: Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self> {
        VoidAssign::copy_assign(this.clone(), src.as_pointer());
        Ptr::clone(&this.clone())
    }
}
impl Default for VoidAssign {
    fn default() -> Self {
        {
            {
                let __v: Value<VoidAssign> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                VoidAssign::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    Movable,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct HoldsVoidAssign {
    #[offset(0)]
    #[byte_size(4)]
    pub v: VoidAssign,
}
impl HoldsVoidAssign {
    pub fn constructor_1(this: Ptr<Self>) {
        VoidAssign::constructor_1(field_ptr!(this, v));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Partial::constructor_1(1, 100));
    object!(b, Partial::constructor_1(2, 200));
    object!(c, Partial::constructor_1(3, 300));
    assign!(a = b);
    assert!(({ (*a.borrow()).v } == 2) && ({ (*a.borrow()).keep } == 100));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 1));
    assign!(c = *assign!(a = b));
    assert!(({ (*c.borrow()).v } == 2) && ({ (*c.borrow()).keep } == 300));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 3));
    assign!(a = a);
    assert!((assigns_0.with(|rc| *rc.borrow()) == 3));
    ({
        let _o: Value<Partial> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Partial::constructor_1(_o.as_pointer(), 9, 900);
        assign!(a = _o)
    });
    assert!(({ (*a.borrow()).v } == 9) && ({ (*a.borrow()).keep } == 100));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 4));
    let ra: Ptr<Partial> = a.as_pointer();
    assign!(ra = c);
    assert!(({ (*a.borrow()).v } == 2));
    let mut pa: Ptr<Partial> = (a.as_pointer());
    assign!(*pa = b);
    assert!(({ (*a.borrow()).v } == 2));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 6));
    object!(h, Holder, |h| {
        Partial::constructor_1(field_ptr!(h.clone(), p), 4, 40);
        {
            Partial::constructor_1(field_ptr!(h.clone(), arr).decay().offset(0), 5, 50);
            Partial::constructor_1(field_ptr!(h.clone(), arr).decay().offset(1), 6, 60);
        };
    });
    assign!(*field_ptr!(h.as_pointer(), p) = b);
    assign!(*array_field_ptr!(h.as_pointer(), arr).offset((1) as isize) = c);
    assert!(({ (*h.borrow()).p.v } == 2) && ({ (*h.borrow()).p.keep } == 40));
    assert!(
        (array_elem!(h.as_pointer(), arr, 1).with(|__s| __s.v) == 2)
            && (array_elem!(h.as_pointer(), arr, 1).with(|__s| __s.keep) == 60)
    );
    assert!((assigns_0.with(|rc| *rc.borrow()) == 8));
    object!(n, NonConstAssign::constructor_1());
    object!(n1, NonConstAssign::constructor_1());
    object!(n2, NonConstAssign::constructor_1());
    object!(cn, NonConstAssign::constructor_1());
    NonConstAssign::operator_assign_2(n1.as_pointer(), n.as_pointer());
    NonConstAssign::operator_assign_3(n2.as_pointer(), cn.as_pointer());
    assert!(({ (*n1.borrow()).mark } == 1));
    assert!(({ (*n2.borrow()).mark } == 10));
    object!(r, RefQualified::constructor_1());
    object!(r1, RefQualified::constructor_1());
    assign!(r1 = r);
    assert!(({ (*r1.borrow()).mark } == 1));
    object!(h2, Holder, |h2| {
        Partial::constructor_1(field_ptr!(h2.clone(), p), 7, 70);
        {
            Partial::constructor_1(field_ptr!(h2.clone(), arr).decay().offset(0), 8, 80);
            Partial::constructor_1(field_ptr!(h2.clone(), arr).decay().offset(1), 9, 90);
        };
    });
    assign!(h2 = h);
    assert!(({ (*h2.borrow()).p.v } == 2) && ({ (*h2.borrow()).p.keep } == 70));
    assert!(
        (array_elem!(h2.as_pointer(), arr, 1).with(|__s| __s.v) == 2)
            && (array_elem!(h2.as_pointer(), arr, 1).with(|__s| __s.keep) == 90)
    );
    assert!((assigns_0.with(|rc| *rc.borrow()) == 11));
    object!(cc1, CopyCounted::constructor_1(1));
    object!(cc2, CopyCounted::constructor_1(2));
    assign!(cc1 = cc2);
    assert!(({ (*cc1.borrow()).v } == 2));
    object!(hc1, HasCopyCounted, |hc1| {
        CopyCounted::constructor_1(field_ptr!(hc1.clone(), c), 1);
        {
            CopyCounted::constructor_1(field_ptr!(hc1.clone(), arr).decay().offset(0), 2);
            CopyCounted::constructor_1(field_ptr!(hc1.clone(), arr).decay().offset(1), 3);
        };
    });
    object!(hc2, HasCopyCounted, |hc2| {
        CopyCounted::constructor_1(field_ptr!(hc2.clone(), c), 4);
        {
            CopyCounted::constructor_1(field_ptr!(hc2.clone(), arr).decay().offset(0), 5);
            CopyCounted::constructor_1(field_ptr!(hc2.clone(), arr).decay().offset(1), 6);
        };
    });
    assign!(hc1 = hc2);
    assert!(
        (({ (*hc1.borrow()).c.v } == 4)
            && (array_elem!(hc1.as_pointer(), arr, 0).with(|__s| __s.v) == 5))
            && (array_elem!(hc1.as_pointer(), arr, 1).with(|__s| __s.v) == 6)
    );
    assert!((copies_1.with(|rc| *rc.borrow()) == 0));
    object!(e1, ExplicitOperatorCall::constructor_1());
    object!(e2, ExplicitOperatorCall::constructor_1());
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(5));
        MoveConstructible::push_moved(
            &field_ref!(e1.as_pointer(), w).as_pointer(),
            __tmp_1.as_pointer(),
        )
    });
    assign!(e2 = e1);
    assert!(
        ({
            (((*e2.borrow()).w.len() == 1_usize)
                && ((vec_elem!(e2.as_pointer(), w, 0_usize).read()) == 5))
                && ((*e1.borrow()).w.len() == 1_usize)
        })
    );
    object!(sw1, Swapped::constructor_1(1));
    object!(sw2, Swapped::constructor_1(2));
    ({
        let _o: Value<Swapped> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Swapped::constructor_2(_o.as_pointer(), LvalueRef::bind(sw2.as_pointer()));
        Swapped::copy_assign(sw1.as_pointer(), ParameterObject::bind(_o.as_pointer()))
    });
    assert!(({ (*sw1.borrow()).v } == 2) && (swap_copies_2.with(|rc| *rc.borrow()) == 1));
    object!(hs1, HoldsSwapped, |hs1| {
        Swapped::constructor_1(field_ptr!(hs1.clone(), s), 3);
    });
    object!(hs2, HoldsSwapped, |hs2| {
        Swapped::constructor_1(field_ptr!(hs2.clone(), s), 4);
    });
    assign!(hs1 = hs2);
    assert!(({ (*hs1.borrow()).s.v } == 4) && (swap_copies_2.with(|rc| *rc.borrow()) == 2));
    object!(hv1, HoldsVoidAssign::constructor_1());
    object!(hv2, HoldsVoidAssign::constructor_1());
    assign!(hv1 = hv2);
    assert!(({ (*hv1.borrow()).v.x } == 5));
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = assigns_0.with(|_| ());
    let _ = copies_1.with(|_| ());
    let _ = swap_copies_2.with(|_| ());
}
