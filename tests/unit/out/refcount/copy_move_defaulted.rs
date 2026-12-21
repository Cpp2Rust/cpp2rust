extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise)]
#[memberwise(copy_assign, move_assign)]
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
impl Explicit {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, inner).write(Inner { x: (v * 10) });
        field!(this, arr).write(Box::<[_]>::from([v, (v + 1)]));
    }
}
impl Destructible for Explicit {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct DefaultCopyUserMove {
    #[offset(0)]
    pub v: i32,
}
impl DefaultCopyUserMove {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<DefaultCopyUserMove>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveAssignable for DefaultCopyUserMove {
    fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<DefaultCopyUserMove>,
    ) -> LvalueRef<DefaultCopyUserMove> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(4)]
pub struct UserCopyDefaultMove {
    #[offset(0)]
    pub v: i32,
}
impl UserCopyDefaultMove {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<UserCopyDefaultMove>>) {
        let o = o.as_pointer();
        field!(this, v).write((o.with(|__s| __s.v) + 100));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<UserCopyDefaultMove>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
}
impl CopyAssignable for UserCopyDefaultMove {
    fn copy_assign(
        this: LvalueRef<Self>,
        o: LvalueRef<Const<UserCopyDefaultMove>>,
    ) -> LvalueRef<UserCopyDefaultMove> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write((o.with(|__s| __s.v) + 100));
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(64)]
pub struct Buffer {
    #[offset(0)]
    #[byte_size(24)]
    pub data: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub rows: CxxVector<CxxVector<i32>>,
    #[offset(48)]
    pub n: i32,
    #[offset(52)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[i32]>,
}
impl Buffer {
    pub fn constructor_1(this: Ptr<Self>, n: i32) {
        let n: Value<i32> = Rc::new(RefCell::new(n));
        Constructor::construct(
            (field_ptr!(this, data)),
            (
                ({ ((*n.borrow()) as usize) }),
                (n.as_pointer()).bind_lvalue_const(),
            ),
        );
        Constructor::construct((field_ptr!(this, rows)), ());
        field!(this, n).write((*n.borrow()));
        field!(this, arr).write(Box::<[_]>::from([(*n.borrow()), ((*n.borrow()) + 1)]));
        CxxVector::push_back(
            (field_ptr!(this, rows)).bind_lvalue(),
            (field_ptr!(this, data)).bind_lvalue_const(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Buffer>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, data)),
            ((field_ptr!(_a0, data)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, rows)),
            ((field_ptr!(_a0, rows)).bind_rvalue(),),
        );
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
        field!(this, arr).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| (*_a0.upgrade().deref()).arr[(__i) as usize],
        )));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(48)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(24)]
    pub data: CxxVector<i32>,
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
impl Owner {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Owner>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, data)),
            ((field_ptr!(_a0, data)).bind_rvalue(),),
        );
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
        field!(this, arr).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| (*_a0.upgrade().deref()).arr[(__i) as usize],
        )));
        field!(this, p).write(field!(_a0, p).with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, data)), ());
        field!(this, n).write(0_i32);
        field!(this, arr).write((0..2).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!(this, p).write(None);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Copyable {
    #[offset(0)]
    #[byte_size(24)]
    pub data: CxxVector<i32>,
}
impl Copyable {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Copyable>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, data)),
            ((field_ptr!(_a0, data)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, data)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: Inner,
    #[offset(4)]
    #[byte_size(16)]
    pub e: Explicit,
    #[offset(24)]
    #[byte_size(8)]
    pub p: Option<Value<i32>>,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, inner).write(Inner { x: v });
        Explicit::constructor_1(field_ptr!(this, e), v);
        field!(this, p).write(None);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        field!(this, inner).write({ (*_a0.upgrade().deref()).inner });
        field!(this, e).write({ (*_a0.upgrade().deref()).e.clone() });
        field!(this, p).write(field!(_a0, p).with_mut(|__v: &mut Option<Value<i32>>| __v.take()));
    }
}
pub fn same_0(a: LvalueRef<Const<Explicit>>, b: LvalueRef<Const<Explicit>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ((({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) })
        && ({ a.with(|__s| __s.inner.x) } == { b.with(|__s| __s.inner.x) }))
        && ({ (array_elem!(a, arr, 0).read()) } == { (array_elem!(b, arr, 0).read()) }))
        && ({ (array_elem!(a, arr, 1).read()) } == { (array_elem!(b, arr, 1).read()) });
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct SeesThis {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<SeesThis>,
}
impl SeesThis {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl CopyAssignable for SeesThis {
    fn copy_assign(this: LvalueRef<Self>, _a0: LvalueRef<Const<SeesThis>>) -> LvalueRef<SeesThis> {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        field!(this, self_).write((this).clone());
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for SeesThis {
    fn move_assign(this: LvalueRef<Self>, _a0: RvalueRef<SeesThis>) -> LvalueRef<SeesThis> {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        field!(this, self_).write((this).clone());
        return LvalueRef::bind((this).clone());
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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct HasSeesThis {
    #[offset(0)]
    #[byte_size(8)]
    pub s: SeesThis,
    #[offset(8)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl HasSeesThis {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(<SeesThis>::default());
        Constructor::construct((field_ptr!(this, v)), ());
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct Counted_int_ {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub moves: i32,
}
impl Counted_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<Counted_int_>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
    }
}
impl MoveAssignable for Counted_int_ {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Counted_int_>) -> LvalueRef<Counted_int_> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
        return LvalueRef::bind((this).clone());
    }
}
impl Default for Counted_int_ {
    fn default() -> Self {
        { Counted_int_ { v: 0_i32, moves: 0 } }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct HasCounted {
    #[offset(0)]
    #[byte_size(8)]
    pub c: Counted_int_,
    #[offset(8)]
    #[byte_size(24)]
    pub w: CxxVector<i32>,
}
impl HasCounted {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<HasCounted>) {
        let _a0 = _a0.as_pointer();
        Counted_int_::constructor_2(field_ptr!(this, c), RvalueRef::bind(field_ptr!(_a0, c)));
        Constructor::construct((field_ptr!(this, w)), ((field_ptr!(_a0, w)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, c).write(<Counted_int_>::default());
        Constructor::construct((field_ptr!(this, w)), ());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct CtorSeesThis {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<CtorSeesThis>,
    #[offset(8)]
    pub id: i32,
}
impl CtorSeesThis {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, self_).write((this).clone());
        field!(this, id).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, mut id: i32) {
        CtorSeesThis::constructor_1(this.clone());
        field!(this, id).write(id);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<CtorSeesThis>>) {
        let _a0 = _a0.as_pointer();
        field!(this, self_).write((this).clone());
        field!(this, id).write(0);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<CtorSeesThis>) {
        let _a0 = _a0.as_pointer();
        field!(this, self_).write((this).clone());
        field!(this, id).write(0);
    }
}
impl CopyAssignable for CtorSeesThis {
    fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<CtorSeesThis>>,
    ) -> LvalueRef<CtorSeesThis> {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for CtorSeesThis {
    fn move_assign(this: LvalueRef<Self>, _a0: RvalueRef<CtorSeesThis>) -> LvalueRef<CtorSeesThis> {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct HasCtorSeesThis {
    #[offset(0)]
    #[byte_size(16)]
    pub x: CtorSeesThis,
    #[offset(16)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl HasCtorSeesThis {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<HasCtorSeesThis>>) {
        let _a0 = _a0.as_pointer();
        CtorSeesThis::constructor_3(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        Constructor::construct(
            (field_ptr!(this, v)),
            ((field_ptr!(_a0, v)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<HasCtorSeesThis>) {
        let _a0 = _a0.as_pointer();
        CtorSeesThis::constructor_4(field_ptr!(this, x), RvalueRef::bind(field_ptr!(_a0, x)));
        Constructor::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CtorSeesThis::constructor_1(field_ptr!(this, x));
        Constructor::construct((field_ptr!(this, v)), ());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct InitsCtorSeesThis {
    #[offset(0)]
    #[byte_size(16)]
    pub x: CtorSeesThis,
    #[offset(16)]
    #[byte_size(16)]
    pub y: CtorSeesThis,
}
impl InitsCtorSeesThis {
    pub fn constructor_1(this: Ptr<Self>) {
        CtorSeesThis::constructor_2(field_ptr!(this, x), 1);
        CtorSeesThis::constructor_2(field_ptr!(this, y), 2);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<InitsCtorSeesThis>>) {
        let _a0 = _a0.as_pointer();
        CtorSeesThis::constructor_3(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        CtorSeesThis::constructor_3(field_ptr!(this, y), LvalueRef::bind(field_ptr!(_a0, y)));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<InitsCtorSeesThis>) {
        let _a0 = _a0.as_pointer();
        CtorSeesThis::constructor_4(field_ptr!(this, x), RvalueRef::bind(field_ptr!(_a0, x)));
        CtorSeesThis::constructor_4(field_ptr!(this, y), RvalueRef::bind(field_ptr!(_a0, y)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct OutOfLineDefaulted {
    #[offset(0)]
    #[byte_size(16)]
    pub x: CtorSeesThis,
    #[offset(16)]
    pub v: i32,
}
impl OutOfLineDefaulted {
    pub fn construct(this: Ptr<Self>) {
        CtorSeesThis::constructor_1(field_ptr!(this, x));
        field!(this, v).write(1);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<OutOfLineDefaulted>>) {
        let _a0 = _a0.as_pointer();
        CtorSeesThis::constructor_3(field_ptr!(this, x), LvalueRef::bind(field_ptr!(_a0, x)));
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
}
impl OutOfLineDefaulted {}
impl OutOfLineDefaulted {}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(40)]
pub struct OutOfLineAssign {
    #[offset(0)]
    #[byte_size(8)]
    pub s: SeesThis,
    #[offset(8)]
    pub v: i32,
    #[offset(16)]
    #[byte_size(24)]
    pub w: CxxVector<i32>,
}
impl OutOfLineAssign {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(<SeesThis>::default());
        field!(this, v).write(1);
        Constructor::construct((field_ptr!(this, w)), ());
    }
}
impl CopyAssignable for OutOfLineAssign {
    fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<OutOfLineAssign>>,
    ) -> LvalueRef<OutOfLineAssign> {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        assign!(*field_ptr!(this, s) = *field_ptr!(_a0, s));
        field!(this, v).write(_a0.with(|__s| __s.v));
        CopyAssignable::copy_assign(
            (field_ptr!(this, w)).bind_lvalue(),
            (field_ptr!(_a0, w)).bind_lvalue_const(),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for OutOfLineAssign {
    fn move_assign(
        this: LvalueRef<Self>,
        _a0: RvalueRef<OutOfLineAssign>,
    ) -> LvalueRef<OutOfLineAssign> {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        assign!(*field_ptr!(this, s) = RvalueRef(*field_ptr!(_a0, s)));
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
        MoveAssignable::move_assign(
            (field_ptr!(this, w)).bind_lvalue(),
            (field_ptr!(_a0, w)).bind_rvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Explicit::constructor_1(1));
    let b: Value<Explicit> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_b = std::mem::DropGuard::new(b.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let c: Value<Explicit> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_c = std::mem::DropGuard::new(c.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let d: Value<Explicit> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_d = std::mem::DropGuard::new(d.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    assert!(
        ((({
            same_0(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }) && ({
            same_0(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        })) && ({
            same_0(
                LvalueRef::bind(d.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }))
    );
    object!(e, Explicit::constructor_1(2));
    object!(f, Explicit::constructor_1(3));
    assign!(e = b);
    assign!(f = RvalueRef(c));
    assert!(
        (({
            same_0(
                LvalueRef::bind(e.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) && ({
            same_0(
                LvalueRef::bind(f.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        }))
    );
    object!(g, Explicit::constructor_1(4));
    assign!(g = *(assign!(e = f)).as_pointer());
    assert!(
        (({
            same_0(
                LvalueRef::bind(g.as_pointer()),
                LvalueRef::bind(f.as_pointer()),
            )
        }) && ({
            same_0(
                LvalueRef::bind(e.as_pointer()),
                LvalueRef::bind(f.as_pointer()),
            )
        }))
    );
    let mut i: Implicit = Implicit {
        v: 5,
        inner: Inner { x: 50 },
        arr: Box::<[_]>::from([5, 6]),
    };
    let mut j: Implicit = (i).clone();
    let mut k: Implicit = (i).clone();
    assert!((((j.v == 5) && (j.inner.x == 50)) && (j.arr[(1) as usize] == 6)));
    assert!(((i.v == 5) && (k.v == 5)));
    let mut l: Implicit = Implicit {
        v: 0,
        inner: Inner { x: 0 },
        arr: Box::<[_]>::from([0, 0]),
    };
    l = (j).clone();
    assert!((((l.v == 5) && (l.inner.x == 50)) && (l.arr[(0) as usize] == 5)));
    object!(vec_, (CxxVector<Explicit>), |vec_| Constructor::construct(
        (vec_.clone()),
        ()
    ));
    CxxVector::push_back(
        (vec_.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_0: Value<Explicit > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (vec_.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_0, Explicit::constructor_1(__tmp_0.as_pointer(), 9))).bind_rvalue(),
        )
    };
    assert!(
        (((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (0_usize)))
            .as_pointer()
            .with(|__s| __s.v)
            == 1)
            && ((CxxVector::element((vec_.as_pointer()).bind_lvalue(), (1_usize)))
                .as_pointer()
                .with(|__s| __s.v)
                == 9))
    );
    object!(m, DefaultCopyUserMove::constructor_1(7));
    let m1: Value<DefaultCopyUserMove> = Rc::new(RefCell::new((*m.borrow())));
    object!(
        m2,
        DefaultCopyUserMove::constructor_3(RvalueRef::bind(m.as_pointer()))
    );
    assert!(
        ((({ (*m1.borrow()).v } == 7) && ({ (*m2.borrow()).v } == 7))
            && ({ (*m.borrow()).v } == 0))
    );
    object!(m3, DefaultCopyUserMove::constructor_1(1));
    object!(m4, DefaultCopyUserMove::constructor_1(1));
    assign!(m3 = m1);
    assign!(m4 = RvalueRef(m1));
    assert!(
        ((({ (*m3.borrow()).v } == 7) && ({ (*m4.borrow()).v } == 7))
            && ({ (*m1.borrow()).v } == 0))
    );
    object!(u, UserCopyDefaultMove::constructor_1(8));
    object!(
        u1,
        UserCopyDefaultMove::constructor_2(LvalueRef::bind(u.as_pointer()))
    );
    object!(
        u2,
        UserCopyDefaultMove::constructor_3(RvalueRef::bind(u.as_pointer()))
    );
    assert!(
        ((({ (*u1.borrow()).v } == 108) && ({ (*u2.borrow()).v } == 8))
            && ({ (*u.borrow()).v } == 8))
    );
    object!(u3, UserCopyDefaultMove::constructor_1(1));
    object!(u4, UserCopyDefaultMove::constructor_1(1));
    assign!(u3 = u2);
    assign!(u4 = RvalueRef(u2));
    assert!((({ (*u3.borrow()).v } == 108) && ({ (*u4.borrow()).v } == 8)));
    object!(p, Buffer::constructor_1(3));
    object!(q, Buffer::constructor_3(RvalueRef::bind(p.as_pointer())));
    assert!(
        (((({ (*q.borrow()).n } == 3)
            && (CxxVector::size((field_ptr!(q.as_pointer(), data)).bind_lvalue_const())
                == 3_usize))
            && ((CxxVector::element(
                (field_ptr!(q.as_pointer(), data)).bind_lvalue(),
                (2_usize)
            )
            .read())
                == 3))
            && (CxxVector::empty((field_ptr!(p.as_pointer(), data)).bind_lvalue_const())))
    );
    object!(r, Buffer::constructor_1(1));
    assign!(r = RvalueRef(q));
    assert!(
        (((({ (*r.borrow()).n } == 3)
            && (CxxVector::size((field_ptr!(r.as_pointer(), data)).bind_lvalue_const())
                == 3_usize))
            && ((array_elem!(r.as_pointer(), arr, 1).read()) == 4))
            && (CxxVector::empty((field_ptr!(q.as_pointer(), data)).bind_lvalue_const())))
    );
    assert!(
        (((CxxVector::size((field_ptr!(r.as_pointer(), rows)).bind_lvalue_const()) == 1_usize)
            && (CxxVector::size(
                ((CxxVector::element((field_ptr!(r.as_pointer(), rows)).bind_lvalue(), (0_usize)))
                    .as_pointer())
                .bind_lvalue_const()
            ) == 3_usize))
            && (CxxVector::empty((field_ptr!(q.as_pointer(), rows)).bind_lvalue_const())))
    );
    object!(bufs, (CxxVector<Buffer>), |bufs| Constructor::construct(
        (bufs.clone()),
        ()
    ));
    CxxVector::push_back_rvalue(
        (bufs.as_pointer()).bind_lvalue(),
        (r.as_pointer()).bind_rvalue(),
    );
    {
        let __init: Value<Buffer> = Rc::new(RefCell::new({
            let __v: Value<Buffer> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Buffer::constructor_3(
                __v.as_pointer(),
                RvalueRef::bind(
                    (CxxVector::element((bufs.as_pointer()).bind_lvalue(), (0_usize))).as_pointer(),
                ),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (bufs.as_pointer()).bind_lvalue(),
            (RvalueRef::<Buffer>::bind(__init.as_pointer()),),
        )
    };
    assert!(
        ((((CxxVector::element((bufs.as_pointer()).bind_lvalue(), (1_usize)))
            .as_pointer()
            .with(|__s| __s.n)
            == 3)
            && (CxxVector::size(
                (field_ptr!(
                    (CxxVector::element((bufs.as_pointer()).bind_lvalue(), (1_usize))).as_pointer(),
                    data
                ))
                .bind_lvalue_const()
            ) == 3_usize))
            && (CxxVector::empty(
                (field_ptr!(
                    (CxxVector::element((bufs.as_pointer()).bind_lvalue(), (0_usize))).as_pointer(),
                    data
                ))
                .bind_lvalue_const()
            )))
    );
    object!(o1, Owner::constructor_1());
    CxxVector::push_back_rvalue(
        (field_ptr!(o1.as_pointer(), data)).bind_lvalue(),
        ((Rc::new(RefCell::new(5))).as_pointer()).bind_rvalue(),
    );
    (*o1.borrow_mut()).n = 5;
    array_elem!(o1.as_pointer(), arr, 0).write(5);
    array_elem!(o1.as_pointer(), arr, 1).write(6);
    (field_ptr!(o1.as_pointer(), p)).write((Ptr::alloc(7)).to_owned_opt());
    object!(o2, Owner::constructor_3(RvalueRef::bind(o1.as_pointer())));
    assert!(
        (((({ (*o2.borrow()).n } == 5)
            && (CxxVector::size((field_ptr!(o2.as_pointer(), data)).bind_lvalue_const())
                == 1_usize))
            && ((array_elem!(o2.as_pointer(), arr, 1).read()) == 6))
            && ((({ (*o2.borrow()).p.clone() })
                .as_pointer()
                .bind_lvalue()
                .read())
                == 7))
    );
    assert!(
        ((CxxVector::empty((field_ptr!(o1.as_pointer(), data)).bind_lvalue_const()))
            && ((({ (*o1.borrow()).p.clone() }).as_pointer()).is_null()))
    );
    object!(o3, Owner::constructor_1());
    assign!(o3 = RvalueRef(o2));
    assert!(
        (((({ (*o3.borrow()).n } == 5)
            && ((CxxVector::element(
                (field_ptr!(o3.as_pointer(), data)).bind_lvalue(),
                (0_usize)
            )
            .read())
                == 5))
            && ((array_elem!(o3.as_pointer(), arr, 0).read()) == 5))
            && ((({ (*o3.borrow()).p.clone() })
                .as_pointer()
                .bind_lvalue()
                .read())
                == 7))
    );
    assert!(
        ((CxxVector::empty((field_ptr!(o2.as_pointer(), data)).bind_lvalue_const()))
            && ((({ (*o2.borrow()).p.clone() }).as_pointer()).is_null()))
    );
    object!(c1, (Copyable), |c1| {
        Constructor::construct(
            (field_ptr!(c1.clone(), data)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    let c2: Value<Copyable> = Rc::new(RefCell::new((*c1.borrow()).clone()));
    let _dtor_c2 = std::mem::DropGuard::new(c2.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    object!(
        c3,
        Copyable::constructor_3(RvalueRef::bind(c1.as_pointer()))
    );
    assert!(
        ((CxxVector::size((field_ptr!(c2.as_pointer(), data)).bind_lvalue_const()) == 2_usize)
            && (CxxVector::size((field_ptr!(c3.as_pointer(), data)).bind_lvalue_const())
                == 2_usize))
    );
    assert!((CxxVector::empty((field_ptr!(c1.as_pointer(), data)).bind_lvalue_const())));
    object!(c4, Copyable::constructor_1());
    assign!(c4 = RvalueRef(c3));
    assert!(
        (((CxxVector::element((field_ptr!(c4.as_pointer(), data)).bind_lvalue(), (1_usize))
            .read())
            == 2)
            && (CxxVector::empty((field_ptr!(c3.as_pointer(), data)).bind_lvalue_const())))
    );
    object!(h1, Holder::constructor_1(4));
    (field_ptr!(h1.as_pointer(), p)).write((Ptr::alloc(9)).to_owned_opt());
    object!(h2, Holder::constructor_4(RvalueRef::bind(h1.as_pointer())));
    assert!(
        (((({ (*h2.borrow()).inner.x } == 4) && ({ (*h2.borrow()).e.v } == 4))
            && ((({ (*h2.borrow()).p.clone() })
                .as_pointer()
                .bind_lvalue()
                .read())
                == 9))
            && ((({ (*h1.borrow()).p.clone() }).as_pointer()).is_null()))
    );
    object!(h3, Holder::constructor_1(1));
    assign!(h3 = RvalueRef(h2));
    assert!(
        (((({ (*h3.borrow()).inner.x } == 4)
            && ((array_elem!(field_ptr!(h3.as_pointer(), e), arr, 1).read()) == 5))
            && ((({ (*h3.borrow()).p.clone() })
                .as_pointer()
                .bind_lvalue()
                .read())
                == 9))
            && ((({ (*h2.borrow()).p.clone() }).as_pointer()).is_null()))
    );
    object!(t1, HasSeesThis::constructor_1());
    object!(t2, HasSeesThis::constructor_1());
    object!(t3, HasSeesThis::constructor_1());
    assign!(t2 = RvalueRef(t1));
    assert!(({ { (*t2.borrow()).s.self_.clone() } } == { (field_ptr!(t2.as_pointer(), s)) }));
    assign!(t3 = t2);
    assert!(({ { (*t3.borrow()).s.self_.clone() } } == { (field_ptr!(t3.as_pointer(), s)) }));
    object!(k1, HasCounted::constructor_1());
    object!(
        k2,
        HasCounted::constructor_3(RvalueRef::bind(k1.as_pointer()))
    );
    assert!(({ (*k2.borrow()).c.moves } == 1));
    object!(k3, HasCounted::constructor_1());
    assign!(k3 = RvalueRef(k2));
    assert!(({ (*k3.borrow()).c.moves } == 2));
    {
        object!(d, CtorSeesThis::constructor_1());
        assert!(({ { (*d.borrow()).self_.clone() } } == { (d.as_pointer()) }));
        object!(
            e,
            CtorSeesThis::constructor_3(LvalueRef::bind(d.as_pointer()))
        );
        assert!(({ { (*e.borrow()).self_.clone() } } == { (e.as_pointer()) }));
        object!(f, CtorSeesThis::constructor_2(3));
        assert!(
            (({ { (*f.borrow()).self_.clone() } } == { (f.as_pointer()) })
                && ({ (*f.borrow()).id } == 3))
        );
        object!(h1, HasCtorSeesThis::constructor_1());
        assert!(({ { (*h1.borrow()).x.self_.clone() } } == { (field_ptr!(h1.as_pointer(), x)) }));
        object!(
            h2,
            HasCtorSeesThis::constructor_2(LvalueRef::bind(h1.as_pointer()))
        );
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        object!(
            h3,
            HasCtorSeesThis::constructor_3(RvalueRef::bind(h1.as_pointer()))
        );
        assert!(({ { (*h3.borrow()).x.self_.clone() } } == { (field_ptr!(h3.as_pointer(), x)) }));
        assign!(h2 = RvalueRef(h3));
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        assign!(h2 = h1);
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        object!(i, InitsCtorSeesThis::constructor_1());
        assert!(
            (({ { (*i.borrow()).x.self_.clone() } } == { (field_ptr!(i.as_pointer(), x)) })
                && ({ (*i.borrow()).x.id } == 1))
        );
        assert!(
            (({ { (*i.borrow()).y.self_.clone() } } == { (field_ptr!(i.as_pointer(), y)) })
                && ({ (*i.borrow()).y.id } == 2))
        );
        let mut p: Ptr<CtorSeesThis> = {
            let __p = Ptr::alloc(<CtorSeesThis>::zero_init());
            CtorSeesThis::constructor_2(__p.clone(), 4);
            __p
        };
        assert!(
            (({ p.with(|__s| __s.self_.clone()) } == { (p).clone() })
                && (p.with(|__s| __s.id) == 4))
        );
        p.delete();
        object!(o1, OutOfLineDefaulted());
        assert!(
            (({ (*o1.borrow()).v } == 1)
                && ({ { (*o1.borrow()).x.self_.clone() } } == {
                    (field_ptr!(o1.as_pointer(), x))
                }))
        );
        (*o1.borrow_mut()).v = 2;
        object!(
            o2,
            OutOfLineDefaulted::constructor_2(LvalueRef::bind(o1.as_pointer()))
        );
        assert!(
            (({ (*o2.borrow()).v } == 2)
                && ({ { (*o2.borrow()).x.self_.clone() } } == {
                    (field_ptr!(o2.as_pointer(), x))
                }))
        );
        object!(a1, OutOfLineAssign::constructor_1());
        object!(a2, OutOfLineAssign::constructor_1());
        object!(a3, OutOfLineAssign::constructor_1());
        (*a1.borrow_mut()).v = 3;
        CxxVector::push_back_rvalue(
            (field_ptr!(a1.as_pointer(), w)).bind_lvalue(),
            ((Rc::new(RefCell::new(4))).as_pointer()).bind_rvalue(),
        );
        assign!(a2 = a1);
        assert!(
            ((({ (*a2.borrow()).v } == 3)
                && (CxxVector::size((field_ptr!(a2.as_pointer(), w)).bind_lvalue_const())
                    == 1_usize))
                && (CxxVector::size((field_ptr!(a1.as_pointer(), w)).bind_lvalue_const())
                    == 1_usize))
        );
        assert!(({ { (*a2.borrow()).s.self_.clone() } } == { (field_ptr!(a2.as_pointer(), s)) }));
        assign!(a3 = RvalueRef(a2));
        assert!(
            ((({ (*a3.borrow()).v } == 3)
                && (CxxVector::size((field_ptr!(a3.as_pointer(), w)).bind_lvalue_const())
                    == 1_usize))
                && ({ { (*a3.borrow()).s.self_.clone() } } == {
                    (field_ptr!(a3.as_pointer(), s))
                }))
        );
        let r: Ptr<OutOfLineAssign> = ((assign!(a1 = a3)).as_pointer());
        assert!(({ (r).clone() } == { (a1.as_pointer()) }));
    }
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Explicit {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Explicit {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Buffer {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Buffer::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {}
