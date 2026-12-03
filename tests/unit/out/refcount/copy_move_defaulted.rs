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
    TriviallyDefaultConstructible,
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
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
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
impl ConstructibleFrom<(i32,)> for Explicit {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
        field!(this, inner).write(Inner { x: (v * 10) });
        field!(this, arr).write(Box::new([v, (v + 1)]));
    }
}
impl ConvertibleTo<Explicit> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Explicit {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Explicit as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Explicit> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Explicit {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Explicit as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Explicit> for RvalueRef<i32> {}
impl Destructible for Explicit {
    fn destroy(this: Ptr<Self>) {}
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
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
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    Swappable,
    Default,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct DefaultCopyUserMove {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<(i32,)> for DefaultCopyUserMove {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
    }
}
impl ConvertibleTo<DefaultCopyUserMove> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for DefaultCopyUserMove {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <DefaultCopyUserMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<DefaultCopyUserMove> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for DefaultCopyUserMove {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <DefaultCopyUserMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<DefaultCopyUserMove> for RvalueRef<i32> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for DefaultCopyUserMove {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<DefaultCopyUserMove>,)) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl MoveConstructible for DefaultCopyUserMove {}
impl ConvertibleTo<DefaultCopyUserMove> for RvalueRef<DefaultCopyUserMove> {}
impl MoveAssignable for DefaultCopyUserMove {
    fn move_assign(this: Ptr<Self>, o: RvalueRef<DefaultCopyUserMove>) -> Ptr<DefaultCopyUserMove> {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        return (this).clone();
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
#[memberwise(move_constructor, move_assign)]
#[byte_size(4)]
pub struct UserCopyDefaultMove {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<(i32,)> for UserCopyDefaultMove {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
    }
}
impl ConvertibleTo<UserCopyDefaultMove> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for UserCopyDefaultMove {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <UserCopyDefaultMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<UserCopyDefaultMove> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for UserCopyDefaultMove {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <UserCopyDefaultMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<UserCopyDefaultMove> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for UserCopyDefaultMove {
    fn constructor(this: Ptr<Self>, (o,): (LvalueRef<Const<UserCopyDefaultMove>>,)) {
        let o = o.as_pointer();
        field!(this, v).write((o.with(|__s| __s.v) + 100));
    }
}
impl CopyConstructible for UserCopyDefaultMove {}
impl ConvertibleTo<UserCopyDefaultMove> for LvalueRef<Const<UserCopyDefaultMove>> {}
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
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Swappable,
)]
#[memberwise(move_constructor, move_assign)]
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
impl ConstructibleFrom<(i32,)> for Buffer {
    fn constructor(this: Ptr<Self>, (n,): (i32,)) {
        let n: Value<i32> = Rc::new(RefCell::new(n));
        field!(this, data).write(
            (0..({ ((*n.borrow()) as usize) }))
                .map(|_| copy_constructed(n.as_pointer().clone()))
                .collect(),
        );
        field!(this, rows).write(Vec::new());
        field!(this, n).write((*n.borrow()));
        field!(this, arr).write(Box::new([(*n.borrow()), ((*n.borrow()) + 1)]));
        CopyConstructible::push_copied(
            &field_ref!(this, rows).as_pointer(),
            field_ref!(this, data).as_pointer(),
        );
    }
}
impl ConvertibleTo<Buffer> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Buffer {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Buffer as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Buffer> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Buffer {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Buffer as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Buffer> for RvalueRef<i32> {}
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
impl ConstructibleFrom<()> for Owner {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, data).write(Vec::new());
        field!(this, n).write(0_i32);
        field!(this, arr).write((0..2).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!(this, p).write(None);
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
impl ConstructibleFrom<()> for Copyable {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, data).write(Vec::new());
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Swappable,
)]
#[memberwise(move_constructor, move_assign)]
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
impl ConstructibleFrom<(i32,)> for Holder {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, inner).write(Inner { x: v });
        <Explicit as ConstructibleFrom<(i32,)>>::constructor(field_ptr!(this, e), (v,));
        field!(this, p).write(None);
    }
}
impl ConvertibleTo<Holder> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Holder {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Holder as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Holder> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Holder {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Holder as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Holder> for RvalueRef<i32> {}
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
impl ConstructibleFrom<()> for SeesThis {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, self_).write(Ptr::<SeesThis>::null());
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
impl ConstructibleFrom<()> for HasSeesThis {
    fn constructor(this: Ptr<Self>, _: ()) {
        <SeesThis as ConstructibleFrom<()>>::constructor(field_ptr!(this, s), ());
        field!(this, v).write(Vec::new());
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
impl ConstructibleFrom<()> for Counted_int_ {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, v).write(0_i32);
        field!(this, moves).write(0);
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Counted_int_ {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<Counted_int_>,)) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
    }
}
impl MoveConstructible for Counted_int_ {}
impl ConvertibleTo<Counted_int_> for RvalueRef<Counted_int_> {}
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
impl ConstructibleFrom<()> for HasCounted {
    fn constructor(this: Ptr<Self>, _: ()) {
        <Counted_int_ as ConstructibleFrom<()>>::constructor(field_ptr!(this, c), ());
        field!(this, w).write(Vec::new());
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Swappable)]
#[byte_size(16)]
pub struct CtorSeesThis {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<CtorSeesThis>,
    #[offset(8)]
    pub id: i32,
}
impl ConstructibleFrom<()> for CtorSeesThis {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, self_).write((this).clone());
        field!(this, id).write(0);
    }
}
impl ConstructibleFrom<(i32,)> for CtorSeesThis {
    fn constructor(this: Ptr<Self>, (mut id,): (i32,)) {
        <CtorSeesThis as ConstructibleFrom<()>>::constructor(this.clone(), ());
        field!(this, id).write(id);
    }
}
impl ConvertibleTo<CtorSeesThis> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for CtorSeesThis {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <CtorSeesThis as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<CtorSeesThis> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for CtorSeesThis {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <CtorSeesThis as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<CtorSeesThis> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for CtorSeesThis {
    fn constructor(this: Ptr<Self>, (_a0,): (LvalueRef<Const<CtorSeesThis>>,)) {
        let _a0 = _a0.as_pointer();
        field!(this, self_).write((this).clone());
        field!(this, id).write(0);
    }
}
impl CopyConstructible for CtorSeesThis {}
impl ConvertibleTo<CtorSeesThis> for LvalueRef<Const<CtorSeesThis>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for CtorSeesThis {
    fn constructor(this: Ptr<Self>, (_a0,): (RvalueRef<CtorSeesThis>,)) {
        let _a0 = _a0.as_pointer();
        field!(this, self_).write((this).clone());
        field!(this, id).write(0);
    }
}
impl MoveConstructible for CtorSeesThis {}
impl ConvertibleTo<CtorSeesThis> for RvalueRef<CtorSeesThis> {}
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
impl Default for CtorSeesThis {
    fn default() -> Self {
        {
            {
                let __v: Value<CtorSeesThis> = Rc::new(RefCell::new(<CtorSeesThis>::zero_init()));
                <CtorSeesThis as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Swappable, Default,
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
impl ConstructibleFrom<()> for HasCtorSeesThis {
    fn constructor(this: Ptr<Self>, _: ()) {
        <CtorSeesThis as ConstructibleFrom<()>>::constructor(field_ptr!(this, x), ());
        field!(this, v).write(Vec::new());
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Swappable)]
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
impl ConstructibleFrom<()> for InitsCtorSeesThis {
    fn constructor(this: Ptr<Self>, _: ()) {
        <CtorSeesThis as ConstructibleFrom<(i32,)>>::constructor(field_ptr!(this, x), (1,));
        <CtorSeesThis as ConstructibleFrom<(i32,)>>::constructor(field_ptr!(this, y), (2,));
    }
}
impl Default for InitsCtorSeesThis {
    fn default() -> Self {
        {
            {
                let __v: Value<InitsCtorSeesThis> =
                    Rc::new(RefCell::new(<InitsCtorSeesThis>::zero_init()));
                <InitsCtorSeesThis as ConstructibleFrom<()>>::constructor(__v.as_pointer(), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    Destructible,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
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
impl OutOfLineDefaulted {
    pub fn construct(this: Ptr<Self>) {
        <CtorSeesThis as ConstructibleFrom<()>>::constructor(field_ptr!(this, x), ());
        field!(this, v).write(1);
    }
}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for OutOfLineDefaulted {
    fn constructor(this: Ptr<Self>, (_a0,): (LvalueRef<Const<OutOfLineDefaulted>>,)) {
        let _a0 = _a0.as_pointer();
        <CtorSeesThis as ConstructibleFrom<(LvalueRef<Const<CtorSeesThis>>,)>>::constructor(
            field_ptr!(this, x),
            (LvalueRef::bind(field_ptr!(_a0, x)),),
        );
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
}
impl CopyConstructible for OutOfLineDefaulted {}
impl ConvertibleTo<OutOfLineDefaulted> for LvalueRef<Const<OutOfLineDefaulted>> {}
impl ConstructibleFrom<()> for OutOfLineDefaulted {
    fn constructor(this: Ptr<Self>, _: ()) {
        {
            OutOfLineDefaulted::construct(this.clone());
        }
    }
}
impl Default for OutOfLineDefaulted {
    fn default() -> Self {
        {
            {
                let __v: Value<OutOfLineDefaulted> =
                    Rc::new(RefCell::new(<OutOfLineDefaulted>::zero_init()));
                OutOfLineDefaulted::construct(__v.as_pointer());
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
impl ConstructibleFrom<()> for OutOfLineAssign {
    fn constructor(this: Ptr<Self>, _: ()) {
        <SeesThis as ConstructibleFrom<()>>::constructor(field_ptr!(this, s), ());
        field!(this, v).write(1);
        field!(this, w).write(Vec::new());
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
    fn copy_assign(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<OutOfLineAssign>>,
    ) -> Ptr<OutOfLineAssign> {
        let _a0 = _a0.as_pointer();
        assign!(*field_ptr!(this, s) = *field_ptr!(_a0, s));
        field!(this, v).write(_a0.with(|__s| __s.v));
        match (field_ref!(_a0, w).as_pointer(),) {
            (__tmp_0,) => field!(this, w).with_mut(|__b0| {
                (*__b0) = copy_constructed(__tmp_0);
            }),
        };
        return (this).clone();
    }
}
impl MoveAssignable for OutOfLineAssign {
    fn move_assign(this: Ptr<Self>, _a0: RvalueRef<OutOfLineAssign>) -> Ptr<OutOfLineAssign> {
        let _a0 = _a0.as_pointer();
        assign!(*field_ptr!(this, s) = RvalueRef(*field_ptr!(_a0, s)));
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
        field!(this, w).with_mut(|__b0| {
            (*__b0) = field!(_a0, w).with_mut(std::mem::take);
        });
        return (this).clone();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Explicit, (i32,), (1,));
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
    object!(e, Explicit, (i32,), (2,));
    object!(f, Explicit, (i32,), (3,));
    assign!(e = b);
    assign!(f = RvalueRef(c));
    assert!(
        ({ same_0(e.as_pointer(), b.as_pointer(),) })
            && ({ same_0(f.as_pointer(), c.as_pointer(),) })
    );
    object!(g, Explicit, (i32,), (4,));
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
    let vec_: Value<Vec<Explicit>> = Rc::new(RefCell::new(Vec::new()));
    CopyConstructible::push_copied(&vec_.as_pointer(), b.as_pointer());
    match (Rc::new(RefCell::new({
        let __v: Value<Explicit> = Rc::new(RefCell::new(<Explicit>::zero_init()));
        <Explicit as ConstructibleFrom<(i32,)>>::constructor(__v.as_pointer(), (9,));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }))
    .as_pointer(),)
    {
        (__tmp_1,) => MoveConstructible::push_moved(&vec_.as_pointer(), (__tmp_1).clone()),
    };
    assert!(({ (*vec_.borrow())[0_usize].v } == 1) && ({ (*vec_.borrow())[1_usize].v } == 9));
    object!(m, DefaultCopyUserMove, (i32,), (7,));
    let m1: Value<DefaultCopyUserMove> = Rc::new(RefCell::new((*m.borrow())));
    object!(
        m2,
        DefaultCopyUserMove = <RvalueRef<DefaultCopyUserMove>>::bind(m.as_pointer())
    );
    assert!(
        (({ (*m1.borrow()).v } == 7) && ({ (*m2.borrow()).v } == 7)) && ({ (*m.borrow()).v } == 0)
    );
    object!(m3, DefaultCopyUserMove, (i32,), (1,));
    object!(m4, DefaultCopyUserMove, (i32,), (1,));
    assign!(m3 = m1);
    assign!(m4 = RvalueRef(m1));
    assert!(
        (({ (*m3.borrow()).v } == 7) && ({ (*m4.borrow()).v } == 7)) && ({ (*m1.borrow()).v } == 0)
    );
    object!(u, UserCopyDefaultMove, (i32,), (8,));
    object!(
        u1,
        UserCopyDefaultMove = <LvalueRef<Const<UserCopyDefaultMove>>>::bind(u.as_pointer())
    );
    object!(
        u2,
        UserCopyDefaultMove = <RvalueRef<UserCopyDefaultMove>>::bind(u.as_pointer())
    );
    assert!(
        (({ (*u1.borrow()).v } == 108) && ({ (*u2.borrow()).v } == 8))
            && ({ (*u.borrow()).v } == 8)
    );
    object!(u3, UserCopyDefaultMove, (i32,), (1,));
    object!(u4, UserCopyDefaultMove, (i32,), (1,));
    assign!(u3 = u2);
    assign!(u4 = RvalueRef(u2));
    assert!(({ (*u3.borrow()).v } == 108) && ({ (*u4.borrow()).v } == 8));
    object!(p, Buffer, (i32,), (3,));
    object!(q, Buffer = <RvalueRef<Buffer>>::bind(p.as_pointer()));
    assert!(
        ({
            ((({ (*q.borrow()).n } == 3) && ((*q.borrow()).data.len() == 3_usize))
                && ((vec_elem!(q.as_pointer(), data, 2_usize).read()) == 3))
                && ((*p.borrow()).data.is_empty())
        })
    );
    object!(r, Buffer, (i32,), (1,));
    assign!(r = RvalueRef(q));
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
    MoveConstructible::push_moved(&bufs.as_pointer(), r.as_pointer());
    {
        let mut __tmp_2 = {
            {
                let __v: Value<Buffer> = Rc::new(RefCell::new(<Buffer>::zero_init()));
                <Buffer as ConstructibleFrom<(RvalueRef<Buffer>,)>>::constructor(
                    __v.as_pointer(),
                    (RvalueRef::bind(bufs.decay().offset(0_usize)),),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        (*bufs.borrow_mut()).push(__tmp_2);
    };
    assert!(
        ({
            (({ (*bufs.borrow())[1_usize].n } == 3)
                && ((*bufs.borrow())[1_usize].data.len() == 3_usize))
                && ((*bufs.borrow())[0_usize].data.is_empty())
        })
    );
    object!(o1, Owner);
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(5));
        MoveConstructible::push_moved(
            &field_ref!(o1.as_pointer(), data).as_pointer(),
            __tmp_3.as_pointer(),
        )
    });
    (*o1.borrow_mut()).n = 5;
    array_elem!(o1.as_pointer(), arr, 0).write(5);
    array_elem!(o1.as_pointer(), arr, 1).write(6);
    field_ptr!(o1.as_pointer(), p).write(Ptr::alloc(7).to_owned_opt());
    object!(o2, Owner = <RvalueRef<Owner>>::bind(o1.as_pointer()));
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
    object!(o3, Owner);
    assign!(o3 = RvalueRef(o2));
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
    object!(c3, Copyable = <RvalueRef<Copyable>>::bind(c1.as_pointer()));
    assert!(({ (c2.data.len() == 2_usize) && ((*c3.borrow()).data.len() == 2_usize) }));
    assert!(({ (*c1.borrow()).data.is_empty() }));
    object!(c4, Copyable);
    assign!(c4 = RvalueRef(c3));
    assert!(
        ({
            ((vec_elem!(c4.as_pointer(), data, 1_usize).read()) == 2)
                && ((*c3.borrow()).data.is_empty())
        })
    );
    object!(h1, Holder, (i32,), (4,));
    field_ptr!(h1.as_pointer(), p).write(Ptr::alloc(9).to_owned_opt());
    object!(h2, Holder = <RvalueRef<Holder>>::bind(h1.as_pointer()));
    assert!(
        ((({ (*h2.borrow()).inner.x } == 4) && ({ (*h2.borrow()).e.v } == 4))
            && (({ (*h2.borrow()).p.clone() }.as_pointer().read()) == 9))
            && (({ (*h1.borrow()).p.clone() }.as_pointer()).is_null())
    );
    object!(h3, Holder, (i32,), (1,));
    assign!(h3 = RvalueRef(h2));
    assert!(
        ((({ (*h3.borrow()).inner.x } == 4)
            && ((array_elem!(field_ptr!(h3.as_pointer(), e), arr, 1).read()) == 5))
            && (({ (*h3.borrow()).p.clone() }.as_pointer().read()) == 9))
            && (({ (*h2.borrow()).p.clone() }.as_pointer()).is_null())
    );
    object!(t1, HasSeesThis);
    object!(t2, HasSeesThis);
    object!(t3, HasSeesThis);
    assign!(t2 = RvalueRef(t1));
    assert!(({ { (*t2.borrow()).s.self_.clone() } } == { (field_ptr!(t2.as_pointer(), s)) }));
    assign!(t3 = t2);
    assert!(({ { (*t3.borrow()).s.self_.clone() } } == { (field_ptr!(t3.as_pointer(), s)) }));
    object!(k1, HasCounted);
    object!(k2, HasCounted, RvalueRef::bind(k1.as_pointer()));
    assert!(({ (*k2.borrow()).c.moves } == 1));
    object!(k3, HasCounted);
    assign!(k3 = RvalueRef(k2));
    assert!(({ (*k3.borrow()).c.moves } == 2));
    {
        object!(d, CtorSeesThis);
        assert!(({ { (*d.borrow()).self_.clone() } } == { (d.as_pointer()) }));
        object!(e, CtorSeesThis, LvalueRef::bind(d.as_pointer()));
        assert!(({ { (*e.borrow()).self_.clone() } } == { (e.as_pointer()) }));
        object!(f, CtorSeesThis, (i32,), (3,));
        assert!(
            ({ { (*f.borrow()).self_.clone() } } == { (f.as_pointer()) })
                && ({ (*f.borrow()).id } == 3)
        );
        object!(h1, HasCtorSeesThis);
        assert!(({ { (*h1.borrow()).x.self_.clone() } } == { (field_ptr!(h1.as_pointer(), x)) }));
        object!(h2, HasCtorSeesThis, LvalueRef::bind(h1.as_pointer()));
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        object!(h3, HasCtorSeesThis, RvalueRef::bind(h1.as_pointer()));
        assert!(({ { (*h3.borrow()).x.self_.clone() } } == { (field_ptr!(h3.as_pointer(), x)) }));
        assign!(h2 = RvalueRef(h3));
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        assign!(h2 = h1);
        assert!(({ { (*h2.borrow()).x.self_.clone() } } == { (field_ptr!(h2.as_pointer(), x)) }));
        object!(i, InitsCtorSeesThis);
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
            <CtorSeesThis as ConstructibleFrom<(i32,)>>::constructor(__p.clone(), (4,));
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
        object!(o2, OutOfLineDefaulted, LvalueRef::bind(o1.as_pointer()));
        assert!(
            ({ (*o2.borrow()).v } == 2)
                && ({ { (*o2.borrow()).x.self_.clone() } } == { (field_ptr!(o2.as_pointer(), x)) })
        );
        object!(a1, OutOfLineAssign);
        object!(a2, OutOfLineAssign);
        object!(a3, OutOfLineAssign);
        (*a1.borrow_mut()).v = 3;
        ({
            let __tmp_4: Value<i32> = Rc::new(RefCell::new(4));
            MoveConstructible::push_moved(
                &field_ref!(a1.as_pointer(), w).as_pointer(),
                __tmp_4.as_pointer(),
            )
        });
        assign!(a2 = a1);
        assert!(
            ({
                (({ (*a2.borrow()).v } == 3) && ((*a2.borrow()).w.len() == 1_usize))
                    && ((*a1.borrow()).w.len() == 1_usize)
            })
        );
        assert!(({ { (*a2.borrow()).s.self_.clone() } } == { (field_ptr!(a2.as_pointer(), s)) }));
        assign!(a3 = RvalueRef(a2));
        assert!(
            ({
                (({ (*a3.borrow()).v } == 3) && ((*a3.borrow()).w.len() == 1_usize))
                    && ({ { (*a3.borrow()).s.self_.clone() } } == {
                        (field_ptr!(a3.as_pointer(), s))
                    })
            })
        );
        let r: Ptr<OutOfLineAssign> = (assign!(a1 = a3));
        assert!(({ (r).clone() } == { (a1.as_pointer()) }));
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
