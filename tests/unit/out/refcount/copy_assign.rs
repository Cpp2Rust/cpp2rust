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
    MoveConstructible,
    MoveAssignable,
    Swappable,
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
    MoveConstructible,
    MoveAssignable,
    Swappable,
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
    CopyConstructible,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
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
impl CopyAssignable for Holder {
    fn copy_assign(this: &Ptr<Self>, _a0: Ptr<Holder>) -> Ptr<Holder> {
        ({ CopyAssignable::copy_assign(&field_ptr!((*this), p), field_ptr!(_a0, p)) });
        {
            let mut __i0: usize = 0_usize;
            'loop_: while (__i0 != 2_usize) {
                'for_body: {
                    ({
                        CopyAssignable::copy_assign(
                            &array_field_ptr!((*this), arr).offset((__i0) as isize),
                            array_field_ptr!(_a0, arr).offset((__i0) as isize),
                        )
                    });
                }
                __i0.prefix_inc();
            }
        }
        return (*this).clone();
    }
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
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Default,
)]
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
impl CopyAssignable for CopyCounted {
    fn copy_assign(this: &Ptr<Self>, _a0: Ptr<CopyCounted>) -> Ptr<CopyCounted> {
        field!((*this), v).write(_a0.with(|__s| __s.v));
        return (*this).clone();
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
    CopyConstructible,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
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
impl CopyAssignable for HasCopyCounted {
    fn copy_assign(this: &Ptr<Self>, _a0: Ptr<HasCopyCounted>) -> Ptr<HasCopyCounted> {
        ({ CopyAssignable::copy_assign(&field_ptr!((*this), c), field_ptr!(_a0, c)) });
        {
            let mut __tmp_0 = { (array_field_ptr!((*this), arr)).to_any() };
            __tmp_0.memcpy(&(array_field_ptr!(_a0, arr)).to_any(), 8_usize);
            (__tmp_0).clone()
        };
        return (*this).clone();
    }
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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Partial> = Rc::new(RefCell::new({
        let __v: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
        PartialImpl::construct(&__v.as_pointer(), { 1 }, { 100 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let b: Value<Partial> = Rc::new(RefCell::new({
        let __v: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
        PartialImpl::construct(&__v.as_pointer(), { 2 }, { 200 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let c: Value<Partial> = Rc::new(RefCell::new({
        let __v: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
        PartialImpl::construct(&__v.as_pointer(), { 3 }, { 300 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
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
        let _o: Value<Partial> = Rc::new(RefCell::new({
            let __v: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
            PartialImpl::construct(&__v.as_pointer(), { 9 }, { 900 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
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
    let n: Value<NonConstAssign> = Rc::new(RefCell::new({
        let __v: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::zero_init()));
        NonConstAssignImpl::construct(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let n1: Value<NonConstAssign> = Rc::new(RefCell::new({
        let __v: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::zero_init()));
        NonConstAssignImpl::construct(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let n2: Value<NonConstAssign> = Rc::new(RefCell::new({
        let __v: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::zero_init()));
        NonConstAssignImpl::construct(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let cn: Value<NonConstAssign> = Rc::new(RefCell::new({
        let __v: Value<NonConstAssign> = Rc::new(RefCell::new(<NonConstAssign>::zero_init()));
        NonConstAssignImpl::construct(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    ({ NonConstAssignImpl::operator_assign_2(&n1.as_pointer(), n.as_pointer()) });
    ({ NonConstAssignImpl::operator_assign_3(&n2.as_pointer(), cn.as_pointer()) });
    assert!(({ (*n1.borrow()).mark } == 1));
    assert!(({ (*n2.borrow()).mark } == 10));
    let r: Value<RefQualified> = Rc::new(RefCell::new({
        let __v: Value<RefQualified> = Rc::new(RefCell::new(<RefQualified>::zero_init()));
        RefQualifiedImpl::construct(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let r1: Value<RefQualified> = Rc::new(RefCell::new({
        let __v: Value<RefQualified> = Rc::new(RefCell::new(<RefQualified>::zero_init()));
        RefQualifiedImpl::construct(&__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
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
    let cc1: Value<CopyCounted> = Rc::new(RefCell::new({
        let __v: Value<CopyCounted> = Rc::new(RefCell::new(<CopyCounted>::zero_init()));
        CopyCountedImpl::construct(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let cc2: Value<CopyCounted> = Rc::new(RefCell::new({
        let __v: Value<CopyCounted> = Rc::new(RefCell::new(<CopyCounted>::zero_init()));
        CopyCountedImpl::construct(&__v.as_pointer(), { 2 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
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
