extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Inner {
    #[offset(0)]
    pub x: i32,
}
#[derive(
    Clone,
    CppRecord,
    VaArg,
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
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
        field!(this, arr).write(Box::new([v, (v + 1)]));
    }
}
impl Destructible for Explicit {
    fn destroy(this: Ptr<Self>) {}
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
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
#[derive(
    Copy, Clone, CppRecord, VaArg, DefaultInitializable, Memberwise, CopyConstructible, Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, RvalueRef<DefaultCopyUserMove >)]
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
    fn move_assign(this: Ptr<Self>, o: RvalueRef<DefaultCopyUserMove>) -> Ptr<DefaultCopyUserMove> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return (this).clone();
    }
}
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<UserCopyDefaultMove >>)]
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
}
impl CopyAssignable for UserCopyDefaultMove {
    fn copy_assign(
        this: Ptr<Self>,
        o: LvalueRef<Const<UserCopyDefaultMove>>,
    ) -> Ptr<UserCopyDefaultMove> {
        let o = o.as_pointer();
        field!(this, v).write((o.with(|__s| __s.v) + 100));
        return (this).clone();
    }
}
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
#[byte_size(64)]
pub struct Buffer {
    #[offset(0)]
    #[byte_size(24)]
    pub data: CxxVector<i32, CxxStdAllocator<i32>>,
    #[offset(24)]
    #[byte_size(24)]
    pub rows: CxxVector<
        CxxVector<i32, CxxStdAllocator<i32>>,
        CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
    >,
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
        field!(this, data).write({object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, (({ ( (*n.borrow()) as usize )  }), (n .as_pointer() ).bind::<LvalueRef<Const<i32 >>>()) )); move_constructed(&__v.as_pointer())} );
        field!(this, rows).write({
            object!(
                __v,
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >
            );
            move_constructed(&__v.as_pointer())
        });
        field!(this, n).write((*n.borrow()));
        field!(this, arr).write(Box::new([(*n.borrow()), ((*n.borrow()) + 1)]));
        CxxVector::push_back(
            (field_ptr!(this, rows)).bind::<LvalueRef<
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >,
            >>(),
            ((field_ptr!(this, data)).reinterpret_cast::<CxxVector<i32, CxxStdAllocator<i32>>>())
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
        );
    }
}
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(24)]
    pub data: CxxVector<i32, CxxStdAllocator<i32>>,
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
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Owner {
    fn default() -> Self {
        {
            Owner {
                data: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
                n: 0_i32,
                arr: (0..2).map(|_| 0_i32).collect::<Box<[i32]>>(),
                p: None,
            }
        }
    }
}
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct Copyable {
    #[offset(0)]
    #[byte_size(24)]
    pub data: CxxVector<i32, CxxStdAllocator<i32>>,
}
impl Copyable {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Copyable {
    fn default() -> Self {
        {
            Copyable {
                data: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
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
impl Holder {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, inner).write(Inner { x: v });
        Explicit::constructor_1(field_ptr!(this, e), v);
        field!(this, p).write(None);
    }
}
pub fn same_0(a: Ptr<Explicit>, b: Ptr<Explicit>) -> bool {
    return ((({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) })
        && ({ a.with(|__s| __s.inner.x) } == { b.with(|__s| __s.inner.x) }))
        && ({ (array_elem!(a, arr, 0).read()) } == { (array_elem!(b, arr, 0).read()) }))
        && ({ (array_elem!(a, arr, 1).read()) } == { (array_elem!(b, arr, 1).read()) });
}
#[derive(CppRecord, Destructible, Conversions)]
#[constructor(constructor_1)]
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
    fn copy_assign(this: Ptr<Self>, _a0: LvalueRef<Const<SeesThis>>) -> Ptr<SeesThis> {
        let _a0 = _a0.as_pointer();
        field!(this, self_).write((this).clone());
        return (this).clone();
    }
}
impl MoveAssignable for SeesThis {
    fn move_assign(this: Ptr<Self>, _a0: RvalueRef<SeesThis>) -> Ptr<SeesThis> {
        let _a0 = _a0.as_pointer();
        field!(this, self_).write((this).clone());
        return (this).clone();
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[derive(Conversions)]
#[constructor(constructor_1)]
#[byte_size(32)]
pub struct HasSeesThis {
    #[offset(0)]
    #[byte_size(8)]
    pub s: SeesThis,
    #[offset(8)]
    #[byte_size(24)]
    pub v: CxxVector<i32, CxxStdAllocator<i32>>,
}
impl HasSeesThis {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for HasSeesThis {
    fn default() -> Self {
        {
            HasSeesThis {
                s: <SeesThis>::default(),
                v: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
#[derive(CppRecord, Destructible, Swappable, Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, RvalueRef<Counted_int_ >)]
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
    fn move_assign(this: Ptr<Self>, o: RvalueRef<Counted_int_>) -> Ptr<Counted_int_> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
        return (this).clone();
    }
}
impl Default for Counted_int_ {
    fn default() -> Self {
        { Counted_int_ { v: 0_i32, moves: 0 } }
    }
}
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
#[byte_size(32)]
pub struct HasCounted {
    #[offset(0)]
    #[byte_size(8)]
    pub c: Counted_int_,
    #[offset(8)]
    #[byte_size(24)]
    pub w: CxxVector<i32, CxxStdAllocator<i32>>,
}
impl HasCounted {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for HasCounted {
    fn default() -> Self {
        {
            HasCounted {
                c: <Counted_int_>::default(),
                w: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
#[derive(CppRecord, Destructible, Swappable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, LvalueRef<Const<CtorSeesThis >>)]
#[constructor(constructor_4, RvalueRef<CtorSeesThis >)]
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
    fn copy_assign(this: Ptr<Self>, _a0: LvalueRef<Const<CtorSeesThis>>) -> Ptr<CtorSeesThis> {
        let _a0 = _a0.as_pointer();
        return (this).clone();
    }
}
impl MoveAssignable for CtorSeesThis {
    fn move_assign(this: Ptr<Self>, _a0: RvalueRef<CtorSeesThis>) -> Ptr<CtorSeesThis> {
        let _a0 = _a0.as_pointer();
        return (this).clone();
    }
}
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(40)]
pub struct HasCtorSeesThis {
    #[offset(0)]
    #[byte_size(16)]
    pub x: CtorSeesThis,
    #[offset(16)]
    #[byte_size(24)]
    pub v: CxxVector<i32, CxxStdAllocator<i32>>,
}
impl HasCtorSeesThis {
    pub fn constructor_1(this: Ptr<Self>) {
        CtorSeesThis::constructor_1(field_ptr!(this, x));
        field!(this, v).write({
            object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
            move_constructed(&__v.as_pointer())
        });
    }
}
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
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
}
#[derive(CppRecord, Destructible, Memberwise, MoveConstructible, MoveAssignable, Swappable)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_2, LvalueRef<Const<OutOfLineDefaulted >>)]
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
impl Constructor<()> for OutOfLineDefaulted {
    fn constructor(this: Ptr<Self>, _: ()) {
        OutOfLineDefaulted::construct(this.clone());
    }
}
impl OutOfLineDefaulted {}
impl OutOfLineDefaulted {}
#[derive(CppRecord, Destructible, Conversions)]
#[constructor(constructor_1)]
#[byte_size(40)]
pub struct OutOfLineAssign {
    #[offset(0)]
    #[byte_size(8)]
    pub s: SeesThis,
    #[offset(8)]
    pub v: i32,
    #[offset(16)]
    #[byte_size(24)]
    pub w: CxxVector<i32, CxxStdAllocator<i32>>,
}
impl OutOfLineAssign {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for OutOfLineAssign {
    fn default() -> Self {
        {
            OutOfLineAssign {
                s: <SeesThis>::default(),
                v: 1,
                w: {
                    object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
impl CopyAssignable for OutOfLineAssign {
    fn copy_assign(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<OutOfLineAssign>>,
    ) -> Ptr<OutOfLineAssign> {
        let _a0 = _a0.as_pointer();
        assign!(*field_ptr!(this, s) = *field_ptr!(_a0, s));
        field!(this, v).write(_a0.with(|__s| __s.v));
        CopyAssignable::copy_assign(
            (field_ptr!(this, w))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
                .as_pointer(),
            (field_ptr!(_a0, w)).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>(),
        );
        return (this).clone();
    }
}
impl MoveAssignable for OutOfLineAssign {
    fn move_assign(this: Ptr<Self>, _a0: RvalueRef<OutOfLineAssign>) -> Ptr<OutOfLineAssign> {
        let _a0 = _a0.as_pointer();
        assign!(*field_ptr!(this, s) = RvalueRef(*field_ptr!(_a0, s)));
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
        MoveAssignable::move_assign(
            (field_ptr!(this, w))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>()
                .as_pointer(),
            (field_ptr!(_a0, w)).bind::<RvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
        );
        return (this).clone();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Explicit::constructor_1(1));
    let b: Value<Explicit> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_b =
        std::mem::DropGuard::new(b.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    let c: Value<Explicit> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_c =
        std::mem::DropGuard::new(c.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    let d: Value<Explicit> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_d =
        std::mem::DropGuard::new(d.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    assert!(
        (({ same_0(b.as_pointer(), a.as_pointer(),) })
            && ({ same_0(c.as_pointer(), a.as_pointer(),) }))
            && ({ same_0(d.as_pointer(), a.as_pointer(),) })
    );
    object!(e, Explicit::constructor_1(2));
    object!(f, Explicit::constructor_1(3));
    assign!(e = b);
    assign!(f = RvalueRef(c));
    assert!(
        ({ same_0(e.as_pointer(), b.as_pointer(),) })
            && ({ same_0(f.as_pointer(), c.as_pointer(),) })
    );
    object!(g, Explicit::constructor_1(4));
    assign!(g = *assign!(e = f));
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
    let vec_: Value<CxxVector<Explicit, CxxStdAllocator<Explicit>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Explicit , CxxStdAllocator<Explicit > >);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::push_back(
        (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Explicit, CxxStdAllocator<Explicit>>>>(),
        (b.as_pointer()).bind::<LvalueRef<Const<Explicit>>>(),
    );
    {
        let __tmp_1: Value<Explicit> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            Explicit::constructor_1(__tmp_1.as_pointer(), 9);
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => CxxVector::push_back_rvalue(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Explicit, CxxStdAllocator<Explicit>>>>(),
                ((__tmp_0).clone()).bind::<RvalueRef<Explicit>>(),
            ),
        }
    };
    assert!(
        (CxxVector::element(
            (vec_.as_pointer()).bind::<LvalueRef<CxxVector<Explicit, CxxStdAllocator<Explicit>>>>(),
            0_usize
        )
        .with(|__s| __s.v)
            == 1)
            && (CxxVector::element(
                (vec_.as_pointer())
                    .bind::<LvalueRef<CxxVector<Explicit, CxxStdAllocator<Explicit>>>>(),
                1_usize
            )
            .with(|__s| __s.v)
                == 9)
    );
    object!(m, DefaultCopyUserMove::constructor_1(7));
    let m1: Value<DefaultCopyUserMove> = Rc::new(RefCell::new((*m.borrow())));
    object!(
        m2,
        DefaultCopyUserMove::constructor_3(RvalueRef::bind(m.as_pointer()))
    );
    assert!(
        (({ (*m1.borrow()).v } == 7) && ({ (*m2.borrow()).v } == 7)) && ({ (*m.borrow()).v } == 0)
    );
    object!(m3, DefaultCopyUserMove::constructor_1(1));
    object!(m4, DefaultCopyUserMove::constructor_1(1));
    assign!(m3 = m1);
    assign!(m4 = RvalueRef(m1));
    assert!(
        (({ (*m3.borrow()).v } == 7) && ({ (*m4.borrow()).v } == 7)) && ({ (*m1.borrow()).v } == 0)
    );
    object!(u, UserCopyDefaultMove::constructor_1(8));
    object!(
        u1,
        UserCopyDefaultMove::constructor_2(LvalueRef::bind(u.as_pointer()))
    );
    object!(u2, UserCopyDefaultMove, |u2| {
        <UserCopyDefaultMove as MoveConstructible>::move_constructor(
            u2.clone(),
            RvalueRef::bind(u.as_pointer()),
        )
    });
    assert!(
        (({ (*u1.borrow()).v } == 108) && ({ (*u2.borrow()).v } == 8))
            && ({ (*u.borrow()).v } == 8)
    );
    object!(u3, UserCopyDefaultMove::constructor_1(1));
    object!(u4, UserCopyDefaultMove::constructor_1(1));
    assign!(u3 = u2);
    assign!(u4 = RvalueRef(u2));
    assert!(({ (*u3.borrow()).v } == 108) && ({ (*u4.borrow()).v } == 8));
    object!(p, Buffer::constructor_1(3));
    object!(q, Buffer, |q| {
        <Buffer as MoveConstructible>::move_constructor(q.clone(), RvalueRef::bind(p.as_pointer()))
    });
    assert!(
        ((({ (*q.borrow()).n } == 3)
            && (CxxVector::size(
                (field_ptr!(q.as_pointer(), data))
                    .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ) == 3_usize))
            && ((CxxVector::element(
                (field_ptr!(q.as_pointer(), data))
                    .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                2_usize
            )
            .read())
                == 3))
            && (CxxVector::empty(
                (field_ptr!(p.as_pointer(), data))
                    .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ))
    );
    object!(r, Buffer::constructor_1(1));
    assign!(r = RvalueRef(q));
    assert!(
        ((({ (*r.borrow()).n } == 3)
            && (CxxVector::size(
                (field_ptr!(r.as_pointer(), data))
                    .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ) == 3_usize))
            && ((array_elem!(r.as_pointer(), arr, 1).read()) == 4))
            && (CxxVector::empty(
                (field_ptr!(q.as_pointer(), data))
                    .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ))
    );
    assert!(
        ((CxxVector::size((field_ptr!(r.as_pointer(), rows)).bind::<LvalueRef<
            Const<
                CxxVector<
                    CxxVector<i32, CxxStdAllocator<i32>>,
                    CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                >,
            >,
        >>())
            == 1_usize)
            && (CxxVector::size(
                (CxxVector::element(
                    (field_ptr!(r.as_pointer(), rows)).bind::<LvalueRef<
                        CxxVector<
                            CxxVector<i32, CxxStdAllocator<i32>>,
                            CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                        >,
                    >>(),
                    0_usize
                ))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ) == 3_usize))
            && (CxxVector::empty((field_ptr!(q.as_pointer(), rows)).bind::<LvalueRef<
                Const<
                    CxxVector<
                        CxxVector<i32, CxxStdAllocator<i32>>,
                        CxxStdAllocator<CxxVector<i32, CxxStdAllocator<i32>>>,
                    >,
                >,
            >>()))
    );
    let bufs: Value<CxxVector<Buffer, CxxStdAllocator<Buffer>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Buffer , CxxStdAllocator<Buffer > >);
        move_constructed(&__v.as_pointer())
    }));
    CxxVector::push_back_rvalue(
        (bufs.as_pointer()).bind::<LvalueRef<CxxVector<Buffer, CxxStdAllocator<Buffer>>>>(),
        (r.as_pointer()).bind::<RvalueRef<Buffer>>(),
    );
    {
        let __init: Value<Buffer> = Rc::new(RefCell::new({
            let __v: Value<Buffer> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <Buffer as MoveConstructible>::move_constructor(
                __v.as_pointer(),
                RvalueRef::bind(CxxVector::element(
                    (bufs.as_pointer())
                        .bind::<LvalueRef<CxxVector<Buffer, CxxStdAllocator<Buffer>>>>(),
                    0_usize,
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (bufs.as_pointer()).bind::<LvalueRef<CxxVector<Buffer, CxxStdAllocator<Buffer>>>>(),
            (RvalueRef::<Buffer>::bind(__init.as_pointer()),),
        )
    };
    assert!(
        ((CxxVector::element(
            (bufs.as_pointer()).bind::<LvalueRef<CxxVector<Buffer, CxxStdAllocator<Buffer>>>>(),
            1_usize
        )
        .with(|__s| __s.n)
            == 3)
            && (CxxVector::size(
                (field_ptr!(
                    CxxVector::element(
                        (bufs.as_pointer())
                            .bind::<LvalueRef<CxxVector<Buffer, CxxStdAllocator<Buffer>>>>(),
                        1_usize
                    ),
                    data
                ))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ) == 3_usize))
            && (CxxVector::empty(
                (field_ptr!(
                    CxxVector::element(
                        (bufs.as_pointer())
                            .bind::<LvalueRef<CxxVector<Buffer, CxxStdAllocator<Buffer>>>>(),
                        0_usize
                    ),
                    data
                ))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ))
    );
    let o1: Value<Owner> = Rc::new(RefCell::new(<Owner>::default()));
    ({
        let __tmp_2: Value<i32> = Rc::new(RefCell::new(5));
        CxxVector::push_back_rvalue(
            (field_ptr!(o1.as_pointer(), data))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (__tmp_2.as_pointer()).bind::<RvalueRef<i32>>(),
        )
    });
    (*o1.borrow_mut()).n = 5;
    array_elem!(o1.as_pointer(), arr, 0).write(5);
    array_elem!(o1.as_pointer(), arr, 1).write(6);
    field_ptr!(o1.as_pointer(), p).write(Ptr::alloc(7).to_owned_opt());
    object!(o2, Owner, |o2| {
        <Owner as MoveConstructible>::move_constructor(o2.clone(), RvalueRef::bind(o1.as_pointer()))
    });
    assert!(
        ((({ (*o2.borrow()).n } == 5)
            && (CxxVector::size(
                (field_ptr!(o2.as_pointer(), data))
                    .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ) == 1_usize))
            && ((array_elem!(o2.as_pointer(), arr, 1).read()) == 6))
            && (({ (*o2.borrow()).p.clone() }.as_pointer().read()) == 7)
    );
    assert!(
        (CxxVector::empty(
            (field_ptr!(o1.as_pointer(), data))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        )) && (({ (*o1.borrow()).p.clone() }.as_pointer()).is_null())
    );
    let o3: Value<Owner> = Rc::new(RefCell::new(<Owner>::default()));
    assign!(o3 = RvalueRef(o2));
    assert!(
        ((({ (*o3.borrow()).n } == 5)
            && ((CxxVector::element(
                (field_ptr!(o3.as_pointer(), data))
                    .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                0_usize
            )
            .read())
                == 5))
            && ((array_elem!(o3.as_pointer(), arr, 0).read()) == 5))
            && (({ (*o3.borrow()).p.clone() }.as_pointer().read()) == 7)
    );
    assert!(
        (CxxVector::empty(
            (field_ptr!(o2.as_pointer(), data))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        )) && (({ (*o2.borrow()).p.clone() }.as_pointer()).is_null())
    );
    let c1: Value<Copyable> = Rc::new(RefCell::new(Copyable {
        data: {
            object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1 , 2 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i32 >>>(),) ));
            move_constructed(&__v.as_pointer())
        },
    }));
    let c2: Value<Copyable> = Rc::new(RefCell::new((*c1.borrow()).clone()));
    object!(c3, Copyable, |c3| {
        <Copyable as MoveConstructible>::move_constructor(
            c3.clone(),
            RvalueRef::bind(c1.as_pointer()),
        )
    });
    assert!(
        (CxxVector::size(
            (field_ptr!(c2.as_pointer(), data))
                .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 2_usize)
            && (CxxVector::size(
                (field_ptr!(c3.as_pointer(), data))
                    .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ) == 2_usize)
    );
    assert!(CxxVector::empty(
        (field_ptr!(c1.as_pointer(), data))
            .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
    ));
    let c4: Value<Copyable> = Rc::new(RefCell::new(<Copyable>::default()));
    assign!(c4 = RvalueRef(c3));
    assert!(
        ((CxxVector::element(
            (field_ptr!(c4.as_pointer(), data))
                .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            1_usize
        )
        .read())
            == 2)
            && (CxxVector::empty(
                (field_ptr!(c3.as_pointer(), data))
                    .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
            ))
    );
    object!(h1, Holder::constructor_1(4));
    field_ptr!(h1.as_pointer(), p).write(Ptr::alloc(9).to_owned_opt());
    object!(h2, Holder, |h2| {
        <Holder as MoveConstructible>::move_constructor(
            h2.clone(),
            RvalueRef::bind(h1.as_pointer()),
        )
    });
    assert!(
        ((({ (*h2.borrow()).inner.x } == 4) && ({ (*h2.borrow()).e.v } == 4))
            && (({ (*h2.borrow()).p.clone() }.as_pointer().read()) == 9))
            && (({ (*h1.borrow()).p.clone() }.as_pointer()).is_null())
    );
    object!(h3, Holder::constructor_1(1));
    assign!(h3 = RvalueRef(h2));
    assert!(
        ((({ (*h3.borrow()).inner.x } == 4)
            && ((array_elem!(field_ptr!(h3.as_pointer(), e), arr, 1).read()) == 5))
            && (({ (*h3.borrow()).p.clone() }.as_pointer().read()) == 9))
            && (({ (*h2.borrow()).p.clone() }.as_pointer()).is_null())
    );
    let t1: Value<HasSeesThis> = Rc::new(RefCell::new(<HasSeesThis>::default()));
    let t2: Value<HasSeesThis> = Rc::new(RefCell::new(<HasSeesThis>::default()));
    let t3: Value<HasSeesThis> = Rc::new(RefCell::new(<HasSeesThis>::default()));
    assign!(t2 = RvalueRef(t1));
    assert!(({ { (*t2.borrow()).s.self_.clone() } } == { (field_ptr!(t2.as_pointer(), s)) }));
    assign!(t3 = t2);
    assert!(({ { (*t3.borrow()).s.self_.clone() } } == { (field_ptr!(t3.as_pointer(), s)) }));
    let k1: Value<HasCounted> = Rc::new(RefCell::new(<HasCounted>::default()));
    object!(k2, HasCounted, |k2| {
        <HasCounted as MoveConstructible>::move_constructor(
            k2.clone(),
            RvalueRef::bind(k1.as_pointer()),
        )
    });
    assert!(({ (*k2.borrow()).c.moves } == 1));
    let k3: Value<HasCounted> = Rc::new(RefCell::new(<HasCounted>::default()));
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
            ({ { (*f.borrow()).self_.clone() } } == { (f.as_pointer()) })
                && ({ (*f.borrow()).id } == 3)
        );
        object!(h1, HasCtorSeesThis::constructor_1());
        assert!(({ { (*h1.borrow()).x.self_.clone() } } == { (field_ptr!(h1.as_pointer(), x)) }));
        object!(h2, HasCtorSeesThis, |h2| {
            <HasCtorSeesThis as CopyConstructible>::copy_constructor(
                h2.clone(),
                LvalueRef::bind(h1.as_pointer()),
            )
        });
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        object!(h3, HasCtorSeesThis, |h3| {
            <HasCtorSeesThis as MoveConstructible>::move_constructor(
                h3.clone(),
                RvalueRef::bind(h1.as_pointer()),
            )
        });
        assert!(({ { (*h3.borrow()).x.self_.clone() } } == { (field_ptr!(h3.as_pointer(), x)) }));
        assign!(h2 = RvalueRef(h3));
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        assign!(h2 = h1);
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        object!(i, InitsCtorSeesThis::constructor_1());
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
            CtorSeesThis::constructor_2(__p.clone(), 4);
            __p
        };
        assert!(
            ({ p.with(|__s| __s.self_.clone()) } == { (p).clone() }) && (p.with(|__s| __s.id) == 4)
        );
        p.delete();
        object!(o1, OutOfLineDefaulted());
        assert!(
            ({ (*o1.borrow()).v } == 1)
                && ({ { (*o1.borrow()).x.self_.clone() } } == { (field_ptr!(o1.as_pointer(), x)) })
        );
        (*o1.borrow_mut()).v = 2;
        object!(
            o2,
            OutOfLineDefaulted::constructor_2(LvalueRef::bind(o1.as_pointer()))
        );
        assert!(
            ({ (*o2.borrow()).v } == 2)
                && ({ { (*o2.borrow()).x.self_.clone() } } == { (field_ptr!(o2.as_pointer(), x)) })
        );
        let a1: Value<OutOfLineAssign> = Rc::new(RefCell::new(<OutOfLineAssign>::default()));
        let a2: Value<OutOfLineAssign> = Rc::new(RefCell::new(<OutOfLineAssign>::default()));
        let a3: Value<OutOfLineAssign> = Rc::new(RefCell::new(<OutOfLineAssign>::default()));
        (*a1.borrow_mut()).v = 3;
        ({
            let __tmp_3: Value<i32> = Rc::new(RefCell::new(4));
            CxxVector::push_back_rvalue(
                (field_ptr!(a1.as_pointer(), w))
                    .bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                (__tmp_3.as_pointer()).bind::<RvalueRef<i32>>(),
            )
        });
        assign!(a2 = a1);
        assert!(
            (({ (*a2.borrow()).v } == 3)
                && (CxxVector::size(
                    (field_ptr!(a2.as_pointer(), w))
                        .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
                ) == 1_usize))
                && (CxxVector::size(
                    (field_ptr!(a1.as_pointer(), w))
                        .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
                ) == 1_usize)
        );
        assert!(({ { (*a2.borrow()).s.self_.clone() } } == { (field_ptr!(a2.as_pointer(), s)) }));
        assign!(a3 = RvalueRef(a2));
        assert!(
            (({ (*a3.borrow()).v } == 3)
                && (CxxVector::size(
                    (field_ptr!(a3.as_pointer(), w))
                        .bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
                ) == 1_usize))
                && ({ { (*a3.borrow()).s.self_.clone() } } == { (field_ptr!(a3.as_pointer(), s)) })
        );
        let r: Ptr<OutOfLineAssign> = (assign!(a1 = a3));
        assert!(({ (r).clone() } == { (a1.as_pointer()) }));
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
