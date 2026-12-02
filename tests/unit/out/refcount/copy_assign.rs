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
    VaArg,
    FnPtrArg,
    Destructible,
    DefaultConstructible,
    Movable,
    Default,
)]
#[byte_size(8)]
pub struct Partial {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub keep: i32,
}
impl CopyConstructible for Partial {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<Partial>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!((*this), keep).write(o.with(|__s| __s.keep));
    }
}
impl CopyAssignable for Partial {
    fn copy_assign(this: &Ptr<Self>, o: Ptr<Partial>) -> Ptr<Partial> {
        if ((*this) == (o)) {
            return (*this).clone();
        }
        field!((*this), v).write(o.with(|__s| __s.v));
        (*assigns_0.with(Value::clone).borrow_mut()).prefix_inc();
        return (*this).clone();
    }
}
impl Clone for Partial {
    fn clone(&self) -> Self {
        let __src: Value<Partial> = Rc::new(RefCell::new(Partial {
            v: self.v.clone(),
            keep: self.keep.clone(),
        }));
        let __v: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(
    Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Destructible, Copyable,
)]
#[byte_size(4)]
pub struct NonConstAssign {
    #[offset(0)]
    pub mark: i32,
}
impl DefaultConstructible for NonConstAssign {
    fn default_constructor(this: &Ptr<Self>) {
        {
            NonConstAssignImpl::construct(this);
        }
    }
}
impl Default for NonConstAssign {
    fn default() -> Self {
        {
            {
                let __v: Value<NonConstAssign> =
                    Rc::new(RefCell::new(<NonConstAssign>::zero_init()));
                NonConstAssignImpl::construct(&__v.as_pointer());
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
)]
#[byte_size(4)]
pub struct RefQualified {
    #[offset(0)]
    pub mark: i32,
}
impl CopyAssignable for RefQualified {
    fn copy_assign(this: &Ptr<Self>, o: Ptr<RefQualified>) -> Ptr<RefQualified> {
        field!((*this), mark).write((o.with(|__s| __s.mark) + 1));
        return (*this).clone();
    }
}
impl DefaultConstructible for RefQualified {
    fn default_constructor(this: &Ptr<Self>) {
        {
            RefQualifiedImpl::construct(this);
        }
    }
}
impl Default for RefQualified {
    fn default() -> Self {
        {
            {
                let __v: Value<RefQualified> = Rc::new(RefCell::new(<RefQualified>::zero_init()));
                RefQualifiedImpl::construct(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
    DefaultConstructible,
    Memberwise,
    MoveConstructible,
    Swappable,
)]
#[memberwise(copy_constructor, copy_assign, move_assign)]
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
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    Memberwise,
    Movable,
    Default,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct CopyCounted {
    #[offset(0)]
    pub v: i32,
}
impl CopyConstructible for CopyCounted {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<CopyCounted>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        (*copies_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Clone for CopyCounted {
    fn clone(&self) -> Self {
        let __src: Value<CopyCounted> = Rc::new(RefCell::new(CopyCounted { v: self.v.clone() }));
        let __v: Value<CopyCounted> = Rc::new(RefCell::new(<CopyCounted>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
    DefaultConstructible,
    Memberwise,
    MoveConstructible,
    Swappable,
)]
#[memberwise(copy_constructor, move_assign, copy_assign)]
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
)]
#[byte_size(24)]
pub struct ExplicitOperatorCall {
    #[offset(0)]
    #[byte_size(24)]
    pub w: Vec<i32>,
}
impl CopyAssignable for ExplicitOperatorCall {
    fn copy_assign(this: &Ptr<Self>, o: Ptr<ExplicitOperatorCall>) -> Ptr<ExplicitOperatorCall> {
        {
            let mut __tmp_0 = { o.with(|__s| __s.w.clone()) };
            field!((*this), w).with_mut(|__b0| {
                (*__b0) = __tmp_0;
            })
        };
        return (*this).clone();
    }
}
impl DefaultConstructible for ExplicitOperatorCall {
    fn default_constructor(this: &Ptr<Self>) {
        {
            ExplicitOperatorCallImpl::construct_1(this);
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
    PartialImpl::construct(&a.as_pointer(), { 1 }, { 100 });
    let b: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
    PartialImpl::construct(&b.as_pointer(), { 2 }, { 200 });
    let c: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
    PartialImpl::construct(&c.as_pointer(), { 3 }, { 300 });
    ({ CopyAssignable::copy_assign(&a.as_pointer(), b.as_pointer()) });
    assert!(({ (*a.borrow()).v } == 2) && ({ (*a.borrow()).keep } == 100));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 1));
    ({
        CopyAssignable::copy_assign(
            &c.as_pointer(),
            ({ CopyAssignable::copy_assign(&a.as_pointer(), b.as_pointer()) }),
        )
    });
    assert!(({ (*c.borrow()).v } == 2) && ({ (*c.borrow()).keep } == 300));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 3));
    ({ CopyAssignable::copy_assign(&a.as_pointer(), a.as_pointer()) });
    assert!((assigns_0.with(|rc| *rc.borrow()) == 3));
    ({
        let _o: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
        PartialImpl::construct(&_o.as_pointer(), { 9 }, { 900 });
        CopyAssignable::copy_assign(&a.as_pointer(), _o.as_pointer())
    });
    assert!(({ (*a.borrow()).v } == 9) && ({ (*a.borrow()).keep } == 100));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 4));
    let ra: Ptr<Partial> = a.as_pointer();
    ({ CopyAssignable::copy_assign(&ra, c.as_pointer()) });
    assert!(({ (*a.borrow()).v } == 2));
    let mut pa: Ptr<Partial> = (a.as_pointer());
    ({ CopyAssignable::copy_assign(&pa, b.as_pointer()) });
    assert!(({ (*a.borrow()).v } == 2));
    assert!((assigns_0.with(|rc| *rc.borrow()) == 6));
    let h: Value<Holder> = Rc::new(RefCell::new(Holder {
        p: {
            let __v: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
            PartialImpl::construct(&__v.as_pointer(), { 4 }, { 40 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        arr: Box::new([
            {
                let __v: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
                PartialImpl::construct(&__v.as_pointer(), { 5 }, { 50 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
                PartialImpl::construct(&__v.as_pointer(), { 6 }, { 60 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ]),
    }));
    ({ CopyAssignable::copy_assign(&field_ptr!(h.as_pointer(), p), b.as_pointer()) });
    ({
        CopyAssignable::copy_assign(
            &array_field_ptr!(h.as_pointer(), arr).offset((1) as isize),
            c.as_pointer(),
        )
    });
    assert!(({ (*h.borrow()).p.v } == 2) && ({ (*h.borrow()).p.keep } == 40));
    assert!(
        (array_elem!(h.as_pointer(), arr, 1).with(|__s| __s.v) == 2)
            && (array_elem!(h.as_pointer(), arr, 1).with(|__s| __s.keep) == 60)
    );
    assert!((assigns_0.with(|rc| *rc.borrow()) == 8));
    let n: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::zero_init()));
    NonConstAssignImpl::construct(&n.as_pointer());
    let n1: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::zero_init()));
    NonConstAssignImpl::construct(&n1.as_pointer());
    let n2: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::zero_init()));
    NonConstAssignImpl::construct(&n2.as_pointer());
    let cn: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::zero_init()));
    NonConstAssignImpl::construct(&cn.as_pointer());
    ({ NonConstAssignImpl::operator_assign_2(&n1.as_pointer(), n.as_pointer()) });
    ({ NonConstAssignImpl::operator_assign_3(&n2.as_pointer(), cn.as_pointer()) });
    assert!(({ (*n1.borrow()).mark } == 1));
    assert!(({ (*n2.borrow()).mark } == 10));
    let r: Value<RefQualified> = Rc::new(RefCell::new(<RefQualified>::zero_init()));
    RefQualifiedImpl::construct(&r.as_pointer());
    let r1: Value<RefQualified> = Rc::new(RefCell::new(<RefQualified>::zero_init()));
    RefQualifiedImpl::construct(&r1.as_pointer());
    ({ CopyAssignable::copy_assign(&r1.as_pointer(), r.as_pointer()) });
    assert!(({ (*r1.borrow()).mark } == 1));
    let h2: Value<Holder> = Rc::new(RefCell::new(Holder {
        p: {
            let __v: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
            PartialImpl::construct(&__v.as_pointer(), { 7 }, { 70 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        arr: Box::new([
            {
                let __v: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
                PartialImpl::construct(&__v.as_pointer(), { 8 }, { 80 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
                PartialImpl::construct(&__v.as_pointer(), { 9 }, { 90 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ]),
    }));
    ({ CopyAssignable::copy_assign(&h2.as_pointer(), h.as_pointer()) });
    assert!(({ (*h2.borrow()).p.v } == 2) && ({ (*h2.borrow()).p.keep } == 70));
    assert!(
        (array_elem!(h2.as_pointer(), arr, 1).with(|__s| __s.v) == 2)
            && (array_elem!(h2.as_pointer(), arr, 1).with(|__s| __s.keep) == 90)
    );
    assert!((assigns_0.with(|rc| *rc.borrow()) == 11));
    let cc1: Value<CopyCounted> = Rc::new(RefCell::new(<CopyCounted>::zero_init()));
    CopyCountedImpl::construct(&cc1.as_pointer(), { 1 });
    let cc2: Value<CopyCounted> = Rc::new(RefCell::new(<CopyCounted>::zero_init()));
    CopyCountedImpl::construct(&cc2.as_pointer(), { 2 });
    ({ CopyAssignable::copy_assign(&cc1.as_pointer(), cc2.as_pointer()) });
    assert!(({ (*cc1.borrow()).v } == 2));
    let hc1: Value<HasCopyCounted> = Rc::new(RefCell::new(HasCopyCounted {
        c: {
            let __v: Value<CopyCounted> = Rc::new(RefCell::new(<CopyCounted>::zero_init()));
            CopyCountedImpl::construct(&__v.as_pointer(), { 1 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        arr: Box::new([
            {
                let __v: Value<CopyCounted> = Rc::new(RefCell::new(<CopyCounted>::zero_init()));
                CopyCountedImpl::construct(&__v.as_pointer(), { 2 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<CopyCounted> = Rc::new(RefCell::new(<CopyCounted>::zero_init()));
                CopyCountedImpl::construct(&__v.as_pointer(), { 3 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ]),
    }));
    let hc2: Value<HasCopyCounted> = Rc::new(RefCell::new(HasCopyCounted {
        c: {
            let __v: Value<CopyCounted> = Rc::new(RefCell::new(<CopyCounted>::zero_init()));
            CopyCountedImpl::construct(&__v.as_pointer(), { 4 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        arr: Box::new([
            {
                let __v: Value<CopyCounted> = Rc::new(RefCell::new(<CopyCounted>::zero_init()));
                CopyCountedImpl::construct(&__v.as_pointer(), { 5 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<CopyCounted> = Rc::new(RefCell::new(<CopyCounted>::zero_init()));
                CopyCountedImpl::construct(&__v.as_pointer(), { 6 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ]),
    }));
    ({ CopyAssignable::copy_assign(&hc1.as_pointer(), hc2.as_pointer()) });
    assert!(
        (({ (*hc1.borrow()).c.v } == 4)
            && (array_elem!(hc1.as_pointer(), arr, 0).with(|__s| __s.v) == 5))
            && (array_elem!(hc1.as_pointer(), arr, 1).with(|__s| __s.v) == 6)
    );
    assert!((copies_1.with(|rc| *rc.borrow()) == 0));
    let e1: Value<ExplicitOperatorCall> =
        Rc::new(RefCell::new(<ExplicitOperatorCall>::zero_init()));
    ExplicitOperatorCallImpl::construct_1(&e1.as_pointer());
    let e2: Value<ExplicitOperatorCall> =
        Rc::new(RefCell::new(<ExplicitOperatorCall>::zero_init()));
    ExplicitOperatorCallImpl::construct_1(&e2.as_pointer());
    {
        let __a1 = 5;
        (*e1.borrow_mut()).w.push(__a1)
    };
    ({ CopyAssignable::copy_assign(&e2.as_pointer(), e1.as_pointer()) });
    assert!(
        ({
            (((*e2.borrow()).w.len() == 1_usize)
                && ((vec_elem!(e2.as_pointer(), w, 0_usize).read()) == 5))
                && ((*e1.borrow()).w.len() == 1_usize)
        })
    );
    return 0;
}
pub trait CopyCountedImpl {
    fn construct(&self, v: i32);
}
impl CopyCountedImpl for Ptr<CopyCounted> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
}
pub trait ExplicitOperatorCallImpl {
    fn construct_1(&self);
}
impl ExplicitOperatorCallImpl for Ptr<ExplicitOperatorCall> {
    fn construct_1(&self) {
        field!((*self), w).write(Vec::new());
    }
}
pub trait NonConstAssignImpl {
    fn construct(&self);
    fn operator_assign_2(&self, o: Ptr<NonConstAssign>) -> Ptr<NonConstAssign>;
    fn operator_assign_3(&self, o: Ptr<NonConstAssign>) -> Ptr<NonConstAssign>;
}
impl NonConstAssignImpl for Ptr<NonConstAssign> {
    fn construct(&self) {
        field!((*self), mark).write(0);
    }
    fn operator_assign_2(&self, o: Ptr<NonConstAssign>) -> Ptr<NonConstAssign> {
        field!((*self), mark).write((o.with(|__s| __s.mark) + 1));
        return (*self).clone();
    }
    fn operator_assign_3(&self, o: Ptr<NonConstAssign>) -> Ptr<NonConstAssign> {
        field!((*self), mark).write((o.with(|__s| __s.mark) + 10));
        return (*self).clone();
    }
}
pub trait PartialImpl {
    fn construct(&self, v: i32, keep: i32);
}
impl PartialImpl for Ptr<Partial> {
    fn construct(&self, mut v: i32, mut keep: i32) {
        field!((*self), v).write(v);
        field!((*self), keep).write(keep);
    }
}
pub trait RefQualifiedImpl {
    fn construct(&self);
}
impl RefQualifiedImpl for Ptr<RefQualified> {
    fn construct(&self) {
        field!((*self), mark).write(0);
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = assigns_0.with(|_| ());
    let _ = copies_1.with(|_| ());
}
