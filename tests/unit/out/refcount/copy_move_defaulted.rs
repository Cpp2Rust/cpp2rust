extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(4)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CppFrom,
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(copy_assign, move_assign)]
#[cpp_from(i32, construct, value)]
#[byte_size(16)]
pub struct Explicit {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    #[byte_size(4)]
    pub inner: Inner,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[i32]>,
}
impl Destructible for Explicit {
    fn destroy(this: &Ptr<Self>) {}
}
impl Default for Explicit {
    fn default() -> Self {
        { <Explicit>::zero_init() }
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
)]
#[byte_size(16)]
pub struct Implicit {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    #[byte_size(4)]
    pub inner: Inner,
    #[offset(8)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[i32]>,
}
impl Default for Implicit {
    fn default() -> Self {
        {
            Implicit {
                v: 0_i32,
                inner: <Inner>::default(),
                arr: (0..2).map(|_| 0_i32).collect::<Box<[i32]>>(),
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
    CppFrom,
    Destructible,
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    Swappable,
    Default,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct DefaultCopyUserMove {
    #[offset(0)]
    pub v: i32,
}
impl MoveConstructible for DefaultCopyUserMove {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<DefaultCopyUserMove>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveAssignable for DefaultCopyUserMove {
    fn move_assign(this: &Ptr<Self>, o: Ptr<DefaultCopyUserMove>) -> Ptr<DefaultCopyUserMove> {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return (*this).clone();
    }
}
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
    Swappable,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct UserCopyDefaultMove {
    #[offset(0)]
    pub v: i32,
}
impl CopyConstructible for UserCopyDefaultMove {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<UserCopyDefaultMove>) {
        field!((*this), v).write((o.with(|__s| __s.v) + 100));
    }
}
impl CopyAssignable for UserCopyDefaultMove {
    fn copy_assign(this: &Ptr<Self>, o: Ptr<UserCopyDefaultMove>) -> Ptr<UserCopyDefaultMove> {
        field!((*this), v).write((o.with(|__s| __s.v) + 100));
        return (*this).clone();
    }
}
impl Clone for UserCopyDefaultMove {
    fn clone(&self) -> Self {
        let __src: Value<UserCopyDefaultMove> =
            Rc::new(RefCell::new(UserCopyDefaultMove { v: self.v.clone() }));
        let __v: Value<UserCopyDefaultMove> =
            Rc::new(RefCell::new(<UserCopyDefaultMove>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    Memberwise,
    Swappable,
)]
#[memberwise(move_constructor, move_assign)]
#[cpp_from(i32, construct, value)]
#[byte_size(64)]
pub struct Buffer {
    #[offset(0)]
    #[byte_size(24)]
    pub data: Vec<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub rows: Vec<Vec<i32>>,
    #[offset(48)]
    pub n: i32,
    #[offset(52)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[i32]>,
}
impl Default for Buffer {
    fn default() -> Self {
        { <Buffer>::zero_init() }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[byte_size(48)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(24)]
    pub data: Vec<i32>,
    #[offset(24)]
    pub n: i32,
    #[offset(28)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[i32]>,
    #[offset(40)]
    #[byte_size(8)]
    pub p: Option<Value<i32>>,
}
impl DefaultConstructible for Owner {
    fn default_constructor(this: &Ptr<Self>) {
        {
            OwnerImpl::construct_1(this);
        }
    }
}
impl Default for Owner {
    fn default() -> Self {
        {
            Owner {
                data: Default::default(),
                n: 0_i32,
                arr: (0..2).map(|_| 0_i32).collect::<Box<[i32]>>(),
                p: None,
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
    Memberwise,
    CopyConstructible,
    Swappable,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[byte_size(24)]
pub struct Copyable {
    #[offset(0)]
    #[byte_size(24)]
    pub data: Vec<i32>,
}
impl DefaultConstructible for Copyable {
    fn default_constructor(this: &Ptr<Self>) {
        {
            CopyableImpl::construct_1(this);
        }
    }
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    CppFrom,
    Destructible,
    DefaultConstructible,
    Memberwise,
    Swappable,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
#[cpp_from(i32, construct, value)]
#[byte_size(32)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: Inner,
    #[offset(4)]
    #[byte_size(16)]
    #[destroy]
    pub e: Explicit,
    #[offset(24)]
    #[byte_size(8)]
    pub p: Option<Value<i32>>,
}
pub fn same_0(a: Ptr<Explicit>, b: Ptr<Explicit>) -> bool {
    return ((({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) })
        && ({ a.with(|__s| __s.inner.x) } == { b.with(|__s| __s.inner.x) }))
        && ({ (array_elem!(a, arr, 0).read()) } == { (array_elem!(b, arr, 0).read()) }))
        && ({ (array_elem!(a, arr, 1).read()) } == { (array_elem!(b, arr, 1).read()) });
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible)]
#[byte_size(8)]
pub struct SeesThis {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<SeesThis>,
}
impl CopyAssignable for SeesThis {
    fn copy_assign(this: &Ptr<Self>, _a0: Ptr<SeesThis>) -> Ptr<SeesThis> {
        field!((*this), self_).write((*this).clone());
        return (*this).clone();
    }
}
impl MoveAssignable for SeesThis {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<SeesThis>) -> Ptr<SeesThis> {
        field!((*this), self_).write((*this).clone());
        return (*this).clone();
    }
}
impl DefaultConstructible for SeesThis {
    fn default_constructor(this: &Ptr<Self>) {
        {
            SeesThisImpl::construct_1(this);
        }
    }
}
impl Default for SeesThis {
    fn default() -> Self {
        {
            SeesThis {
                self_: Ptr::<SeesThis>::null(),
            }
        }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Default)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct HasSeesThis {
    #[offset(0)]
    #[byte_size(8)]
    pub s: SeesThis,
    #[offset(8)]
    #[byte_size(24)]
    pub v: Vec<i32>,
}
impl DefaultConstructible for HasSeesThis {
    fn default_constructor(this: &Ptr<Self>) {
        {
            HasSeesThisImpl::construct_1(this);
        }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Swappable)]
#[byte_size(8)]
pub struct Counted_int_ {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub moves: i32,
}
impl MoveConstructible for Counted_int_ {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<Counted_int_>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!((*this), moves).write((o.with(|__s| __s.moves) + 1));
    }
}
impl MoveAssignable for Counted_int_ {
    fn move_assign(this: &Ptr<Self>, o: Ptr<Counted_int_>) -> Ptr<Counted_int_> {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!((*this), moves).write((o.with(|__s| __s.moves) + 1));
        return (*this).clone();
    }
}
impl DefaultConstructible for Counted_int_ {
    fn default_constructor(this: &Ptr<Self>) {
        {
            Counted_int_Impl::construct(this);
        }
    }
}
impl Default for Counted_int_ {
    fn default() -> Self {
        { Counted_int_ { v: 0_i32, moves: 0 } }
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Swappable, Default,
)]
#[memberwise(move_constructor, move_assign)]
#[byte_size(32)]
pub struct HasCounted {
    #[offset(0)]
    #[byte_size(8)]
    pub c: Counted_int_,
    #[offset(8)]
    #[byte_size(24)]
    pub w: Vec<i32>,
}
impl DefaultConstructible for HasCounted {
    fn default_constructor(this: &Ptr<Self>) {
        {
            HasCountedImpl::construct_1(this);
        }
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom, Destructible, Swappable,
)]
#[cpp_from(i32, construct_1, value)]
#[byte_size(16)]
pub struct CtorSeesThis {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<CtorSeesThis>,
    #[offset(8)]
    pub id: i32,
}
impl CopyConstructible for CtorSeesThis {
    fn copy_constructor(this: &Ptr<Self>, _a0: Ptr<CtorSeesThis>) {
        field!((*this), self_).write((*this).clone());
        field!((*this), id).write(0);
    }
}
impl MoveConstructible for CtorSeesThis {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<CtorSeesThis>) {
        field!((*this), self_).write((*this).clone());
        field!((*this), id).write(0);
    }
}
impl CopyAssignable for CtorSeesThis {
    fn copy_assign(this: &Ptr<Self>, _a0: Ptr<CtorSeesThis>) -> Ptr<CtorSeesThis> {
        return (*this).clone();
    }
}
impl MoveAssignable for CtorSeesThis {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<CtorSeesThis>) -> Ptr<CtorSeesThis> {
        return (*this).clone();
    }
}
impl Clone for CtorSeesThis {
    fn clone(&self) -> Self {
        let __src: Value<CtorSeesThis> = Rc::new(RefCell::new(CtorSeesThis {
            self_: self.self_.clone(),
            id: self.id.clone(),
        }));
        let __v: Value<CtorSeesThis> = Rc::new(RefCell::new(<CtorSeesThis>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
impl DefaultConstructible for CtorSeesThis {
    fn default_constructor(this: &Ptr<Self>) {
        {
            CtorSeesThisImpl::construct_2(this);
        }
    }
}
impl Default for CtorSeesThis {
    fn default() -> Self {
        {
            {
                let __v: Value<CtorSeesThis> = Rc::new(RefCell::new(<CtorSeesThis>::zero_init()));
                CtorSeesThisImpl::construct_2(&__v.as_pointer());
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
    Memberwise,
    Swappable,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[byte_size(40)]
pub struct HasCtorSeesThis {
    #[offset(0)]
    #[byte_size(16)]
    pub x: CtorSeesThis,
    #[offset(16)]
    #[byte_size(24)]
    pub v: Vec<i32>,
}
impl DefaultConstructible for HasCtorSeesThis {
    fn default_constructor(this: &Ptr<Self>) {
        {
            HasCtorSeesThisImpl::construct_1(this);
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
    Memberwise,
    Swappable,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[byte_size(32)]
pub struct InitsCtorSeesThis {
    #[offset(0)]
    #[byte_size(16)]
    pub x: CtorSeesThis,
    #[offset(16)]
    #[byte_size(16)]
    pub y: CtorSeesThis,
}
impl DefaultConstructible for InitsCtorSeesThis {
    fn default_constructor(this: &Ptr<Self>) {
        {
            InitsCtorSeesThisImpl::construct(this);
        }
    }
}
impl Default for InitsCtorSeesThis {
    fn default() -> Self {
        {
            {
                let __v: Value<InitsCtorSeesThis> =
                    Rc::new(RefCell::new(<InitsCtorSeesThis>::zero_init()));
                InitsCtorSeesThisImpl::construct(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Destructible, Memberwise, Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct OutOfLineDefaulted {
    #[offset(0)]
    #[byte_size(16)]
    pub x: CtorSeesThis,
    #[offset(16)]
    pub v: i32,
}
impl CopyConstructible for OutOfLineDefaulted {
    fn copy_constructor(this: &Ptr<Self>, _a0: Ptr<OutOfLineDefaulted>) {
        CopyConstructible::copy_constructor(&field_ptr!(this, x), { field_ptr!(_a0, x) });
        field!((*this), v).write(_a0.with(|__s| __s.v));
    }
}
impl Clone for OutOfLineDefaulted {
    fn clone(&self) -> Self {
        let __src: Value<OutOfLineDefaulted> = Rc::new(RefCell::new(OutOfLineDefaulted {
            x: CtorSeesThis {
                self_: self.x.self_.clone(),
                id: self.x.id.clone(),
            },
            v: self.v.clone(),
        }));
        let __v: Value<OutOfLineDefaulted> =
            Rc::new(RefCell::new(<OutOfLineDefaulted>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
impl DefaultConstructible for OutOfLineDefaulted {
    fn default_constructor(this: &Ptr<Self>) {
        {
            OutOfLineDefaultedImpl::construct(this);
        }
    }
}
impl Default for OutOfLineDefaulted {
    fn default() -> Self {
        {
            {
                let __v: Value<OutOfLineDefaulted> =
                    Rc::new(RefCell::new(<OutOfLineDefaulted>::zero_init()));
                OutOfLineDefaultedImpl::construct(&__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
impl OutOfLineDefaulted {}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible)]
#[byte_size(40)]
pub struct OutOfLineAssign {
    #[offset(0)]
    #[byte_size(8)]
    pub s: SeesThis,
    #[offset(8)]
    pub v: i32,
    #[offset(16)]
    #[byte_size(24)]
    pub w: Vec<i32>,
}
impl DefaultConstructible for OutOfLineAssign {
    fn default_constructor(this: &Ptr<Self>) {
        {
            OutOfLineAssignImpl::construct_1(this);
        }
    }
}
impl Default for OutOfLineAssign {
    fn default() -> Self {
        {
            OutOfLineAssign {
                s: <SeesThis>::default(),
                v: 1,
                w: Default::default(),
            }
        }
    }
}
impl CopyAssignable for OutOfLineAssign {
    fn copy_assign(this: &Ptr<Self>, _a0: Ptr<OutOfLineAssign>) -> Ptr<OutOfLineAssign> {
        ({ CopyAssignable::copy_assign(&field_ptr!((*this), s), field_ptr!(_a0, s)) });
        field!((*this), v).write(_a0.with(|__s| __s.v));
        {
            let mut __tmp_0 = { _a0.with(|__s| __s.w.clone()) };
            field!((*this), w).with_mut(|__b0| {
                (*__b0) = __tmp_0;
            })
        };
        return (*this).clone();
    }
}
impl MoveAssignable for OutOfLineAssign {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<OutOfLineAssign>) -> Ptr<OutOfLineAssign> {
        ({ MoveAssignable::move_assign(&field_ptr!((*this), s), field_ptr!(_a0, s)) });
        field!((*this), v).write({ (*_a0.upgrade().deref()).v });
        field!((*this), w).with_mut(|__b0| {
            (*__b0) = field!(_a0, w).with_mut(std::mem::take);
        });
        return (*this).clone();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Explicit> = Rc::new(RefCell::new(<Explicit>::zero_init()));
    ExplicitImpl::construct(&a.as_pointer(), { 1 });
    let _dtor_a =
        std::mem::DropGuard::new(a.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    let b: Value<Explicit> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_b =
        std::mem::DropGuard::new(b.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    let c: Value<Explicit> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_c =
        std::mem::DropGuard::new(c.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    let d: Value<Explicit> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_d =
        std::mem::DropGuard::new(d.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    assert!(
        (({ same_0(b.as_pointer(), a.as_pointer(),) })
            && ({ same_0(c.as_pointer(), a.as_pointer(),) }))
            && ({ same_0(d.as_pointer(), a.as_pointer(),) })
    );
    let e: Value<Explicit> = Rc::new(RefCell::new(<Explicit>::zero_init()));
    ExplicitImpl::construct(&e.as_pointer(), { 2 });
    let _dtor_e =
        std::mem::DropGuard::new(e.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    let f: Value<Explicit> = Rc::new(RefCell::new(<Explicit>::zero_init()));
    ExplicitImpl::construct(&f.as_pointer(), { 3 });
    let _dtor_f =
        std::mem::DropGuard::new(f.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    ({ CopyAssignable::copy_assign(&e.as_pointer(), b.as_pointer()) });
    ({ MoveAssignable::move_assign(&f.as_pointer(), c.as_pointer()) });
    assert!(
        ({ same_0(e.as_pointer(), b.as_pointer(),) })
            && ({ same_0(f.as_pointer(), c.as_pointer(),) })
    );
    let g: Value<Explicit> = Rc::new(RefCell::new(<Explicit>::zero_init()));
    ExplicitImpl::construct(&g.as_pointer(), { 4 });
    let _dtor_g =
        std::mem::DropGuard::new(g.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    ({
        CopyAssignable::copy_assign(
            &g.as_pointer(),
            ({ CopyAssignable::copy_assign(&e.as_pointer(), f.as_pointer()) }),
        )
    });
    assert!(
        ({ same_0(g.as_pointer(), f.as_pointer(),) })
            && ({ same_0(e.as_pointer(), f.as_pointer(),) })
    );
    let mut i: Implicit = Implicit {
        v: 5,
        inner: Inner { x: 50 },
        arr: Box::new([5, 6]),
    };
    let mut j: Implicit = (i).clone();
    let mut k: Implicit = (i).clone();
    assert!(((j.v == 5) && (j.inner.x == 50)) && (j.arr[(1) as usize] == 6));
    assert!((i.v == 5) && (k.v == 5));
    let mut l: Implicit = Implicit {
        v: 0,
        inner: Inner { x: 0 },
        arr: Box::new([0, 0]),
    };
    l = (j).clone();
    assert!(((l.v == 5) && (l.inner.x == 50)) && (l.arr[(0) as usize] == 5));
    let mut vec_: Vec<Explicit> = Vec::new();
    {
        let a0_clone = (*b.borrow()).clone();
        vec_.push(a0_clone)
    };
    {
        let __a1 = {
            let __v: Value<Explicit> = Rc::new(RefCell::new(<Explicit>::zero_init()));
            ExplicitImpl::construct(&__v.as_pointer(), { 9 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        vec_.push(__a1)
    };
    assert!((vec_[0_usize].v == 1) && (vec_[1_usize].v == 9));
    let m: Value<DefaultCopyUserMove> = Rc::new(RefCell::new(<DefaultCopyUserMove>::zero_init()));
    DefaultCopyUserMoveImpl::construct(&m.as_pointer(), { 7 });
    let m1: Value<DefaultCopyUserMove> = Rc::new(RefCell::new((*m.borrow())));
    let m2: Value<DefaultCopyUserMove> = Rc::new(RefCell::new(<DefaultCopyUserMove>::zero_init()));
    MoveConstructible::move_constructor(&m2.as_pointer(), { m.as_pointer() });
    assert!(
        (({ (*m1.borrow()).v } == 7) && ({ (*m2.borrow()).v } == 7)) && ({ (*m.borrow()).v } == 0)
    );
    let m3: Value<DefaultCopyUserMove> = Rc::new(RefCell::new(<DefaultCopyUserMove>::zero_init()));
    DefaultCopyUserMoveImpl::construct(&m3.as_pointer(), { 1 });
    let m4: Value<DefaultCopyUserMove> = Rc::new(RefCell::new(<DefaultCopyUserMove>::zero_init()));
    DefaultCopyUserMoveImpl::construct(&m4.as_pointer(), { 1 });
    ({ CopyAssignable::copy_assign(&m3.as_pointer(), m1.as_pointer()) });
    ({ MoveAssignable::move_assign(&m4.as_pointer(), m1.as_pointer()) });
    assert!(
        (({ (*m3.borrow()).v } == 7) && ({ (*m4.borrow()).v } == 7)) && ({ (*m1.borrow()).v } == 0)
    );
    let u: Value<UserCopyDefaultMove> = Rc::new(RefCell::new(<UserCopyDefaultMove>::zero_init()));
    UserCopyDefaultMoveImpl::construct(&u.as_pointer(), { 8 });
    let u1: Value<UserCopyDefaultMove> = Rc::new(RefCell::new(<UserCopyDefaultMove>::zero_init()));
    CopyConstructible::copy_constructor(&u1.as_pointer(), { u.as_pointer() });
    let u2: Value<UserCopyDefaultMove> = Rc::new(RefCell::new(<UserCopyDefaultMove>::zero_init()));
    MoveConstructible::move_constructor(&u2.as_pointer(), { u.as_pointer() });
    assert!(
        (({ (*u1.borrow()).v } == 108) && ({ (*u2.borrow()).v } == 8))
            && ({ (*u.borrow()).v } == 8)
    );
    let u3: Value<UserCopyDefaultMove> = Rc::new(RefCell::new(<UserCopyDefaultMove>::zero_init()));
    UserCopyDefaultMoveImpl::construct(&u3.as_pointer(), { 1 });
    let u4: Value<UserCopyDefaultMove> = Rc::new(RefCell::new(<UserCopyDefaultMove>::zero_init()));
    UserCopyDefaultMoveImpl::construct(&u4.as_pointer(), { 1 });
    ({ CopyAssignable::copy_assign(&u3.as_pointer(), u2.as_pointer()) });
    ({ MoveAssignable::move_assign(&u4.as_pointer(), u2.as_pointer()) });
    assert!(({ (*u3.borrow()).v } == 108) && ({ (*u4.borrow()).v } == 8));
    let p: Value<Buffer> = Rc::new(RefCell::new(<Buffer>::zero_init()));
    BufferImpl::construct(&p.as_pointer(), { 3 });
    let q: Value<Buffer> = Rc::new(RefCell::new(<Buffer>::zero_init()));
    MoveConstructible::move_constructor(&q.as_pointer(), { p.as_pointer() });
    assert!(
        ({
            ((({ (*q.borrow()).n } == 3) && ((*q.borrow()).data.len() == 3_usize))
                && ((vec_elem!(q.as_pointer(), data, 2_usize).read()) == 3))
                && ((*p.borrow()).data.is_empty())
        })
    );
    let r: Value<Buffer> = Rc::new(RefCell::new(<Buffer>::zero_init()));
    BufferImpl::construct(&r.as_pointer(), { 1 });
    ({ MoveAssignable::move_assign(&r.as_pointer(), q.as_pointer()) });
    assert!(
        ({
            ((({ (*r.borrow()).n } == 3) && ((*r.borrow()).data.len() == 3_usize))
                && ((array_elem!(r.as_pointer(), arr, 1).read()) == 4))
                && ((*q.borrow()).data.is_empty())
        })
    );
    assert!(
        ({
            (((*r.borrow()).rows.len() == 1_usize)
                && ((*field_ref!(r.as_pointer(), rows)
                    .decay()
                    .offset(0_usize)
                    .upgrade()
                    .deref())
                .len()
                    == 3_usize))
                && ((*q.borrow()).rows.is_empty())
        })
    );
    let bufs: Value<Vec<Buffer>> = Rc::new(RefCell::new(Vec::new()));
    {
        let __a1 = {
            let __v: Value<Buffer> = Rc::new(RefCell::new(<Buffer>::zero_init()));
            MoveConstructible::move_constructor(&__v.as_pointer(), { r.as_pointer() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        (*bufs.borrow_mut()).push(__a1)
    };
    {
        let mut __tmp_1 = {
            {
                let __v: Value<Buffer> = Rc::new(RefCell::new(<Buffer>::zero_init()));
                MoveConstructible::move_constructor(&__v.as_pointer(), {
                    bufs.decay().offset(0_usize)
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*bufs.borrow_mut()).push(__tmp_1);
    };
    assert!(
        ({
            (({ (*bufs.borrow())[1_usize].n } == 3)
                && ((*bufs.borrow())[1_usize].data.len() == 3_usize))
                && ((*bufs.borrow())[0_usize].data.is_empty())
        })
    );
    let o1: Value<Owner> = Rc::new(RefCell::new(<Owner>::zero_init()));
    OwnerImpl::construct_1(&o1.as_pointer());
    {
        let __a1 = 5;
        (*o1.borrow_mut()).data.push(__a1)
    };
    (*o1.borrow_mut()).n = 5;
    array_elem!(o1.as_pointer(), arr, 0).write(5);
    array_elem!(o1.as_pointer(), arr, 1).write(6);
    {
        let _p: Ptr<_> = Ptr::alloc(7);
        field_ptr!(o1.as_pointer(), p).write(_p.to_owned_opt())
    };
    let o2: Value<Owner> = Rc::new(RefCell::new(<Owner>::zero_init()));
    MoveConstructible::move_constructor(&o2.as_pointer(), { o1.as_pointer() });
    assert!(
        ({
            ((({ (*o2.borrow()).n } == 5) && ((*o2.borrow()).data.len() == 1_usize))
                && ((array_elem!(o2.as_pointer(), arr, 1).read()) == 6))
                && (({ (*o2.borrow()).p.clone() }.as_pointer().read()) == 7)
        })
    );
    assert!(
        ({
            ((*o1.borrow()).data.is_empty())
                && (({ (*o1.borrow()).p.clone() }.as_pointer()).is_null())
        })
    );
    let o3: Value<Owner> = Rc::new(RefCell::new(<Owner>::zero_init()));
    OwnerImpl::construct_1(&o3.as_pointer());
    ({ MoveAssignable::move_assign(&o3.as_pointer(), o2.as_pointer()) });
    assert!(
        ((({ (*o3.borrow()).n } == 5)
            && ((vec_elem!(o3.as_pointer(), data, 0_usize).read()) == 5))
            && ((array_elem!(o3.as_pointer(), arr, 0).read()) == 5))
            && (({ (*o3.borrow()).p.clone() }.as_pointer().read()) == 7)
    );
    assert!(
        ({
            ((*o2.borrow()).data.is_empty())
                && (({ (*o2.borrow()).p.clone() }.as_pointer()).is_null())
        })
    );
    let c1: Value<Copyable> = Rc::new(RefCell::new(Copyable {
        data: Vec::from([1, 2]),
    }));
    let mut c2: Copyable = (*c1.borrow()).clone();
    let c3: Value<Copyable> = Rc::new(RefCell::new(<Copyable>::zero_init()));
    MoveConstructible::move_constructor(&c3.as_pointer(), { c1.as_pointer() });
    assert!(({ (c2.data.len() == 2_usize) && ((*c3.borrow()).data.len() == 2_usize) }));
    assert!(({ (*c1.borrow()).data.is_empty() }));
    let c4: Value<Copyable> = Rc::new(RefCell::new(<Copyable>::zero_init()));
    CopyableImpl::construct_1(&c4.as_pointer());
    ({ MoveAssignable::move_assign(&c4.as_pointer(), c3.as_pointer()) });
    assert!(
        ({
            ((vec_elem!(c4.as_pointer(), data, 1_usize).read()) == 2)
                && ((*c3.borrow()).data.is_empty())
        })
    );
    let h1: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
    HolderImpl::construct(&h1.as_pointer(), { 4 });
    let _dtor_h1 =
        std::mem::DropGuard::new(h1.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    {
        let _p: Ptr<_> = Ptr::alloc(9);
        field_ptr!(h1.as_pointer(), p).write(_p.to_owned_opt())
    };
    let h2: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
    MoveConstructible::move_constructor(&h2.as_pointer(), { h1.as_pointer() });
    let _dtor_h2 =
        std::mem::DropGuard::new(h2.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    assert!(
        ((({ (*h2.borrow()).inner.x } == 4) && ({ (*h2.borrow()).e.v } == 4))
            && (({ (*h2.borrow()).p.clone() }.as_pointer().read()) == 9))
            && (({ (*h1.borrow()).p.clone() }.as_pointer()).is_null())
    );
    let h3: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
    HolderImpl::construct(&h3.as_pointer(), { 1 });
    let _dtor_h3 =
        std::mem::DropGuard::new(h3.clone(), |__p| Destructible::destroy(&__p.as_pointer()));
    ({ MoveAssignable::move_assign(&h3.as_pointer(), h2.as_pointer()) });
    assert!(
        ((({ (*h3.borrow()).inner.x } == 4)
            && ((array_elem!(field_ptr!(h3.as_pointer(), e), arr, 1).read()) == 5))
            && (({ (*h3.borrow()).p.clone() }.as_pointer().read()) == 9))
            && (({ (*h2.borrow()).p.clone() }.as_pointer()).is_null())
    );
    let t1: Value<HasSeesThis> = Rc::new(RefCell::new(<HasSeesThis>::zero_init()));
    HasSeesThisImpl::construct_1(&t1.as_pointer());
    let t2: Value<HasSeesThis> = Rc::new(RefCell::new(<HasSeesThis>::zero_init()));
    HasSeesThisImpl::construct_1(&t2.as_pointer());
    let t3: Value<HasSeesThis> = Rc::new(RefCell::new(<HasSeesThis>::zero_init()));
    HasSeesThisImpl::construct_1(&t3.as_pointer());
    ({ MoveAssignable::move_assign(&t2.as_pointer(), t1.as_pointer()) });
    assert!(({ { (*t2.borrow()).s.self_.clone() } } == { (field_ptr!(t2.as_pointer(), s)) }));
    ({ CopyAssignable::copy_assign(&t3.as_pointer(), t2.as_pointer()) });
    assert!(({ { (*t3.borrow()).s.self_.clone() } } == { (field_ptr!(t3.as_pointer(), s)) }));
    let k1: Value<HasCounted> = Rc::new(RefCell::new(<HasCounted>::zero_init()));
    HasCountedImpl::construct_1(&k1.as_pointer());
    let k2: Value<HasCounted> = Rc::new(RefCell::new(<HasCounted>::zero_init()));
    MoveConstructible::move_constructor(&k2.as_pointer(), { k1.as_pointer() });
    assert!(({ (*k2.borrow()).c.moves } == 1));
    let k3: Value<HasCounted> = Rc::new(RefCell::new(<HasCounted>::zero_init()));
    HasCountedImpl::construct_1(&k3.as_pointer());
    ({ MoveAssignable::move_assign(&k3.as_pointer(), k2.as_pointer()) });
    assert!(({ (*k3.borrow()).c.moves } == 2));
    {
        let d: Value<CtorSeesThis> = Rc::new(RefCell::new(<CtorSeesThis>::zero_init()));
        CtorSeesThisImpl::construct_2(&d.as_pointer());
        assert!(({ { (*d.borrow()).self_.clone() } } == { (d.as_pointer()) }));
        let e: Value<CtorSeesThis> = Rc::new(RefCell::new(<CtorSeesThis>::zero_init()));
        CopyConstructible::copy_constructor(&e.as_pointer(), { d.as_pointer() });
        assert!(({ { (*e.borrow()).self_.clone() } } == { (e.as_pointer()) }));
        let f: Value<CtorSeesThis> = Rc::new(RefCell::new(<CtorSeesThis>::zero_init()));
        CtorSeesThisImpl::construct_1(&f.as_pointer(), { 3 });
        assert!(
            ({ { (*f.borrow()).self_.clone() } } == { (f.as_pointer()) })
                && ({ (*f.borrow()).id } == 3)
        );
        let h1: Value<HasCtorSeesThis> = Rc::new(RefCell::new(<HasCtorSeesThis>::zero_init()));
        HasCtorSeesThisImpl::construct_1(&h1.as_pointer());
        assert!(({ { (*h1.borrow()).x.self_.clone() } } == { (field_ptr!(h1.as_pointer(), x)) }));
        let h2: Value<HasCtorSeesThis> = Rc::new(RefCell::new(<HasCtorSeesThis>::zero_init()));
        CopyConstructible::copy_constructor(&h2.as_pointer(), { h1.as_pointer() });
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        let h3: Value<HasCtorSeesThis> = Rc::new(RefCell::new(<HasCtorSeesThis>::zero_init()));
        MoveConstructible::move_constructor(&h3.as_pointer(), { h1.as_pointer() });
        assert!(({ { (*h3.borrow()).x.self_.clone() } } == { (field_ptr!(h3.as_pointer(), x)) }));
        ({ MoveAssignable::move_assign(&h2.as_pointer(), h3.as_pointer()) });
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        ({ CopyAssignable::copy_assign(&h2.as_pointer(), h1.as_pointer()) });
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        let i: Value<InitsCtorSeesThis> = Rc::new(RefCell::new(<InitsCtorSeesThis>::zero_init()));
        InitsCtorSeesThisImpl::construct(&i.as_pointer());
        assert!(
            ({ { (*i.borrow()).x.self_.clone() } } == { (field_ptr!(i.as_pointer(), x)) })
                && ({ (*i.borrow()).x.id } == 1)
        );
        assert!(
            ({ { (*i.borrow()).y.self_.clone() } } == { (field_ptr!(i.as_pointer(), y)) })
                && ({ (*i.borrow()).y.id } == 2)
        );
        let mut p: Ptr<CtorSeesThis> = {
            let __p = Ptr::alloc(<CtorSeesThis>::zero_init());
            CtorSeesThisImpl::construct_1(&__p, { 4 });
            __p
        };
        assert!(
            ({ p.with(|__s| __s.self_.clone()) } == { (p).clone() }) && (p.with(|__s| __s.id) == 4)
        );
        p.delete();
        let o1: Value<OutOfLineDefaulted> =
            Rc::new(RefCell::new(<OutOfLineDefaulted>::zero_init()));
        OutOfLineDefaultedImpl::construct(&o1.as_pointer());
        assert!(
            ({ (*o1.borrow()).v } == 1)
                && ({ { (*o1.borrow()).x.self_.clone() } } == { (field_ptr!(o1.as_pointer(), x)) })
        );
        (*o1.borrow_mut()).v = 2;
        let o2: Value<OutOfLineDefaulted> =
            Rc::new(RefCell::new(<OutOfLineDefaulted>::zero_init()));
        CopyConstructible::copy_constructor(&o2.as_pointer(), { o1.as_pointer() });
        assert!(
            ({ (*o2.borrow()).v } == 2)
                && ({ { (*o2.borrow()).x.self_.clone() } } == { (field_ptr!(o2.as_pointer(), x)) })
        );
        let a1: Value<OutOfLineAssign> = Rc::new(RefCell::new(<OutOfLineAssign>::zero_init()));
        OutOfLineAssignImpl::construct_1(&a1.as_pointer());
        let a2: Value<OutOfLineAssign> = Rc::new(RefCell::new(<OutOfLineAssign>::zero_init()));
        OutOfLineAssignImpl::construct_1(&a2.as_pointer());
        let a3: Value<OutOfLineAssign> = Rc::new(RefCell::new(<OutOfLineAssign>::zero_init()));
        OutOfLineAssignImpl::construct_1(&a3.as_pointer());
        (*a1.borrow_mut()).v = 3;
        {
            let __a1 = 4;
            (*a1.borrow_mut()).w.push(__a1)
        };
        ({ CopyAssignable::copy_assign(&a2.as_pointer(), a1.as_pointer()) });
        assert!(
            ({
                (({ (*a2.borrow()).v } == 3) && ((*a2.borrow()).w.len() == 1_usize))
                    && ((*a1.borrow()).w.len() == 1_usize)
            })
        );
        assert!(({ { (*a2.borrow()).s.self_.clone() } } == { (field_ptr!(a2.as_pointer(), s)) }));
        ({ MoveAssignable::move_assign(&a3.as_pointer(), a2.as_pointer()) });
        assert!(
            ({
                (({ (*a3.borrow()).v } == 3) && ((*a3.borrow()).w.len() == 1_usize))
                    && ({ { (*a3.borrow()).s.self_.clone() } } == {
                        (field_ptr!(a3.as_pointer(), s))
                    })
            })
        );
        let r: Ptr<OutOfLineAssign> =
            ({ CopyAssignable::copy_assign(&a1.as_pointer(), a3.as_pointer()) });
        assert!(({ (r).clone() } == { (a1.as_pointer()) }));
    }
    return 0;
}
pub trait BufferImpl {
    fn construct(&self, n: i32);
}
impl BufferImpl for Ptr<Buffer> {
    fn construct(&self, mut n: i32) {
        field!((*self), data).write(vec![n; (n as usize)]);
        field!((*self), rows).write(Vec::new());
        field!((*self), n).write(n);
        field!((*self), arr).write(Box::new([n, (n + 1)]));
        {
            let a0_clone = (*(*self).upgrade().deref()).data.clone();
            field!((*self), rows).with_mut(|__v: &mut Vec<Vec<i32>>| __v.push(a0_clone))
        };
    }
}
pub trait CopyableImpl {
    fn construct_1(&self);
}
impl CopyableImpl for Ptr<Copyable> {
    fn construct_1(&self) {
        field!((*self), data).write(Vec::new());
    }
}
pub trait Counted_int_Impl {
    fn construct(&self);
}
impl Counted_int_Impl for Ptr<Counted_int_> {
    fn construct(&self) {
        field!((*self), v).write(0_i32);
        field!((*self), moves).write(0);
    }
}
pub trait CtorSeesThisImpl {
    fn construct_2(&self);
    fn construct_1(&self, id: i32);
}
impl CtorSeesThisImpl for Ptr<CtorSeesThis> {
    fn construct_2(&self) {
        field!((*self), self_).write((*self).clone());
        field!((*self), id).write(0);
    }
    fn construct_1(&self, mut id: i32) {
        CtorSeesThisImpl::construct_2(self);
        field!((*self), id).write(id);
    }
}
pub trait DefaultCopyUserMoveImpl {
    fn construct(&self, v: i32);
}
impl DefaultCopyUserMoveImpl for Ptr<DefaultCopyUserMove> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
}
pub trait ExplicitImpl {
    fn construct(&self, v: i32);
}
impl ExplicitImpl for Ptr<Explicit> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
        field!((*self), inner).write(Inner { x: (v * 10) });
        field!((*self), arr).write(Box::new([v, (v + 1)]));
    }
}
pub trait HasCountedImpl {
    fn construct_1(&self);
}
impl HasCountedImpl for Ptr<HasCounted> {
    fn construct_1(&self) {
        Counted_int_Impl::construct(&field_ptr!(self, c));
        field!((*self), w).write(Vec::new());
    }
}
pub trait HasCtorSeesThisImpl {
    fn construct_1(&self);
}
impl HasCtorSeesThisImpl for Ptr<HasCtorSeesThis> {
    fn construct_1(&self) {
        CtorSeesThisImpl::construct_2(&field_ptr!(self, x));
        field!((*self), v).write(Vec::new());
    }
}
pub trait HasSeesThisImpl {
    fn construct_1(&self);
}
impl HasSeesThisImpl for Ptr<HasSeesThis> {
    fn construct_1(&self) {
        SeesThisImpl::construct_1(&field_ptr!(self, s));
        field!((*self), v).write(Vec::new());
    }
}
pub trait HolderImpl {
    fn construct(&self, v: i32);
}
impl HolderImpl for Ptr<Holder> {
    fn construct(&self, mut v: i32) {
        field!((*self), inner).write(Inner { x: v });
        ExplicitImpl::construct(&field_ptr!(self, e), { v });
        field!((*self), p).write(None);
    }
}
pub trait InitsCtorSeesThisImpl {
    fn construct(&self);
}
impl InitsCtorSeesThisImpl for Ptr<InitsCtorSeesThis> {
    fn construct(&self) {
        CtorSeesThisImpl::construct_1(&field_ptr!(self, x), { 1 });
        CtorSeesThisImpl::construct_1(&field_ptr!(self, y), { 2 });
    }
}
pub trait OutOfLineAssignImpl {
    fn construct_1(&self);
}
impl OutOfLineAssignImpl for Ptr<OutOfLineAssign> {
    fn construct_1(&self) {
        SeesThisImpl::construct_1(&field_ptr!(self, s));
        field!((*self), v).write(1);
        field!((*self), w).write(Vec::new());
    }
}
pub trait OutOfLineDefaultedImpl {
    fn construct(&self);
}
impl OutOfLineDefaultedImpl for Ptr<OutOfLineDefaulted> {
    fn construct(&self) {
        CtorSeesThisImpl::construct_2(&field_ptr!(self, x));
        field!((*self), v).write(1);
    }
}
pub trait OwnerImpl {
    fn construct_1(&self);
}
impl OwnerImpl for Ptr<Owner> {
    fn construct_1(&self) {
        field!((*self), data).write(Vec::new());
        field!((*self), n).write(0_i32);
        field!((*self), arr).write((0..2).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!((*self), p).write(None);
    }
}
pub trait SeesThisImpl {
    fn construct_1(&self);
}
impl SeesThisImpl for Ptr<SeesThis> {
    fn construct_1(&self) {
        field!((*self), self_).write(Ptr::<SeesThis>::null());
    }
}
pub trait UserCopyDefaultMoveImpl {
    fn construct(&self, v: i32);
}
impl UserCopyDefaultMoveImpl for Ptr<UserCopyDefaultMove> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
}
pub fn __cpp2rust_init_globals() {}
