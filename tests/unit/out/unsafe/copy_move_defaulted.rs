extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub struct Inner {
    pub x: i32,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
pub struct Explicit {
    pub v: i32,
    pub inner: Inner,
    pub arr: [i32; 2],
}
impl ConstructibleFromUnsafe<(i32,)> for Explicit {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).inner).write(Inner { x: ((v) * (10)) });
        (&raw mut (*this).arr).write([v, ((v) + (1))]);
    }
}
impl ConvertibleToUnsafe<Explicit> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Explicit {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Explicit as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Explicit> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Explicit {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Explicit as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Explicit> for RvalueRefUnsafe<i32> {}
impl DestructibleUnsafe for Explicit {
    unsafe fn destroy(this: *mut Self) {}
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
pub struct Implicit {
    pub v: i32,
    pub inner: Inner,
    pub arr: [i32; 2],
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
pub struct DefaultCopyUserMove {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for DefaultCopyUserMove {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<DefaultCopyUserMove> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for DefaultCopyUserMove {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <DefaultCopyUserMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<DefaultCopyUserMove> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for DefaultCopyUserMove {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <DefaultCopyUserMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<DefaultCopyUserMove> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for DefaultCopyUserMove {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<DefaultCopyUserMove>,)) {
        let o = (o.as_ptr() as *mut DefaultCopyUserMove);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl MoveConstructibleUnsafe for DefaultCopyUserMove {}
impl ConvertibleToUnsafe<DefaultCopyUserMove> for RvalueRefUnsafe<DefaultCopyUserMove> {}
impl MoveAssignableUnsafe for DefaultCopyUserMove {
    unsafe fn move_assign(
        this: *mut Self,
        o: RvalueRefUnsafe<DefaultCopyUserMove>,
    ) -> *mut DefaultCopyUserMove {
        let o = (o.as_ptr() as *mut DefaultCopyUserMove);
        (*this).v = (*o).v;
        (*o).v = 0;
        return &mut (*this);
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
#[memberwise(move_constructor, move_assign)]
pub struct UserCopyDefaultMove {
    pub v: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for UserCopyDefaultMove {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).v).write(v);
    }
}
impl ConvertibleToUnsafe<UserCopyDefaultMove> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for UserCopyDefaultMove {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <UserCopyDefaultMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<UserCopyDefaultMove> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for UserCopyDefaultMove {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <UserCopyDefaultMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<UserCopyDefaultMove> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for UserCopyDefaultMove {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<UserCopyDefaultMove>>,)) {
        let o = (o.as_ptr() as *const UserCopyDefaultMove);
        (&raw mut (*this).v).write((((*o).v) + (100)));
    }
}
impl CopyConstructibleUnsafe for UserCopyDefaultMove {}
impl ConvertibleToUnsafe<UserCopyDefaultMove> for LvalueRefUnsafe<Const<UserCopyDefaultMove>> {}
impl CopyAssignableUnsafe for UserCopyDefaultMove {
    unsafe fn copy_assign(
        this: *mut Self,
        o: LvalueRefUnsafe<Const<UserCopyDefaultMove>>,
    ) -> *mut UserCopyDefaultMove {
        let o = (o.as_ptr() as *const UserCopyDefaultMove);
        (*this).v = (((*o).v) + (100));
        return &mut (*this);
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
#[memberwise(move_constructor, move_assign)]
pub struct Buffer {
    pub data: Vec<i32>,
    pub rows: Vec<Vec<i32>>,
    pub n: i32,
    pub arr: [i32; 2],
}
impl ConstructibleFromUnsafe<(i32,)> for Buffer {
    unsafe fn constructor(this: *mut Self, (mut n,): (i32,)) {
        (&raw mut (*this).data).write(Vec::from_fn((n as usize), |_| {
            copy_constructed_unsafe(&mut n)
        }));
        (&raw mut (*this).rows).write(Vec::new());
        (&raw mut (*this).n).write(n);
        (&raw mut (*this).arr).write([n, ((n) + (1))]);
        (*this).rows.push_copied(&mut (*this).data);
    }
}
impl ConvertibleToUnsafe<Buffer> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Buffer {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Buffer as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Buffer> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Buffer {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Buffer as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Buffer> for RvalueRefUnsafe<i32> {}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
pub struct Owner {
    pub data: Vec<i32>,
    pub n: i32,
    pub arr: [i32; 2],
    pub p: Option<Box<i32>>,
}
impl ConstructibleFromUnsafe<()> for Owner {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).data).write(Vec::new());
        (&raw mut (*this).n).write(0_i32);
        (&raw mut (*this).arr).write([0_i32; 2]);
        (&raw mut (*this).p).write(None);
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
pub struct Copyable {
    pub data: Vec<i32>,
}
impl ConstructibleFromUnsafe<()> for Copyable {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).data).write(Vec::new());
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_constructor, move_assign)]
pub struct Holder {
    pub inner: Inner,
    #[destroy]
    pub e: Explicit,
    pub p: Option<Box<i32>>,
}
impl ConstructibleFromUnsafe<(i32,)> for Holder {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).inner).write(Inner { x: v });
        <Explicit as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut (*this).e, (v,));
        (&raw mut (*this).p).write(None);
    }
}
impl ConvertibleToUnsafe<Holder> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Holder {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Holder as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Holder> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Holder {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Holder as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Holder> for RvalueRefUnsafe<i32> {}
pub unsafe fn same_0(a: *const Explicit, b: *const Explicit) -> bool {
    return (((((*a).v) == ((*b).v)) && (((*a).inner.x) == ((*b).inner.x)))
        && (((*a).arr[(0) as usize]) == ((*b).arr[(0) as usize])))
        && (((*a).arr[(1) as usize]) == ((*b).arr[(1) as usize]));
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct SeesThis {
    pub self_: *mut SeesThis,
}
impl CopyAssignableUnsafe for SeesThis {
    unsafe fn copy_assign(this: *mut Self, _a0: LvalueRefUnsafe<Const<SeesThis>>) -> *mut SeesThis {
        let _a0 = (_a0.as_ptr() as *const SeesThis);
        (*this).self_ = this;
        return &mut (*this);
    }
}
impl MoveAssignableUnsafe for SeesThis {
    unsafe fn move_assign(this: *mut Self, _a0: RvalueRefUnsafe<SeesThis>) -> *mut SeesThis {
        let _a0 = (_a0.as_ptr() as *mut SeesThis);
        (*this).self_ = this;
        return &mut (*this);
    }
}
impl ConstructibleFromUnsafe<()> for SeesThis {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).self_).write(std::ptr::null_mut());
    }
}
impl Default for SeesThis {
    fn default() -> Self {
        unsafe {
            SeesThis {
                self_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, Default)]
#[memberwise(copy_assign, move_assign)]
pub struct HasSeesThis {
    pub s: SeesThis,
    pub v: Vec<i32>,
}
impl ConstructibleFromUnsafe<()> for HasSeesThis {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <SeesThis as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).s, ());
        (&raw mut (*this).v).write(Vec::new());
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe)]
pub struct Counted_int_ {
    pub v: i32,
    pub moves: i32,
}
impl ConstructibleFromUnsafe<()> for Counted_int_ {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).v).write(0_i32);
        (&raw mut (*this).moves).write(0);
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Counted_int_ {
    unsafe fn constructor(this: *mut Self, (o,): (RvalueRefUnsafe<Counted_int_>,)) {
        let o = (o.as_ptr() as *mut Counted_int_);
        (&raw mut (*this).v).write((*o).v);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
    }
}
impl MoveConstructibleUnsafe for Counted_int_ {}
impl ConvertibleToUnsafe<Counted_int_> for RvalueRefUnsafe<Counted_int_> {}
impl MoveAssignableUnsafe for Counted_int_ {
    unsafe fn move_assign(this: *mut Self, o: RvalueRefUnsafe<Counted_int_>) -> *mut Counted_int_ {
        let o = (o.as_ptr() as *mut Counted_int_);
        (*this).v = (*o).v;
        (*this).moves = (((*o).moves) + (1));
        return &mut (*this);
    }
}
impl Default for Counted_int_ {
    fn default() -> Self {
        unsafe { Counted_int_ { v: 0_i32, moves: 0 } }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
pub struct HasCounted {
    pub c: Counted_int_,
    pub w: Vec<i32>,
}
impl ConstructibleFromUnsafe<()> for HasCounted {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <Counted_int_ as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).c, ());
        (&raw mut (*this).w).write(Vec::new());
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, SwappableUnsafe)]
pub struct CtorSeesThis {
    pub self_: *mut CtorSeesThis,
    pub id: i32,
}
impl ConstructibleFromUnsafe<()> for CtorSeesThis {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).id).write(0);
    }
}
impl ConstructibleFromUnsafe<(i32,)> for CtorSeesThis {
    unsafe fn constructor(this: *mut Self, (mut id,): (i32,)) {
        <CtorSeesThis as ConstructibleFromUnsafe<()>>::constructor(this, ());
        (*this).id = id;
    }
}
impl ConvertibleToUnsafe<CtorSeesThis> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for CtorSeesThis {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <CtorSeesThis as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<CtorSeesThis> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for CtorSeesThis {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <CtorSeesThis as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<CtorSeesThis> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CtorSeesThis {
    unsafe fn constructor(this: *mut Self, (_a0,): (LvalueRefUnsafe<Const<CtorSeesThis>>,)) {
        let _a0 = (_a0.as_ptr() as *const CtorSeesThis);
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).id).write(0);
    }
}
impl CopyConstructibleUnsafe for CtorSeesThis {}
impl ConvertibleToUnsafe<CtorSeesThis> for LvalueRefUnsafe<Const<CtorSeesThis>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for CtorSeesThis {
    unsafe fn constructor(this: *mut Self, (_a0,): (RvalueRefUnsafe<CtorSeesThis>,)) {
        let _a0 = (_a0.as_ptr() as *mut CtorSeesThis);
        (&raw mut (*this).self_).write(this);
        (&raw mut (*this).id).write(0);
    }
}
impl MoveConstructibleUnsafe for CtorSeesThis {}
impl ConvertibleToUnsafe<CtorSeesThis> for RvalueRefUnsafe<CtorSeesThis> {}
impl CopyAssignableUnsafe for CtorSeesThis {
    unsafe fn copy_assign(
        this: *mut Self,
        _a0: LvalueRefUnsafe<Const<CtorSeesThis>>,
    ) -> *mut CtorSeesThis {
        let _a0 = (_a0.as_ptr() as *const CtorSeesThis);
        return &mut (*this);
    }
}
impl MoveAssignableUnsafe for CtorSeesThis {
    unsafe fn move_assign(
        this: *mut Self,
        _a0: RvalueRefUnsafe<CtorSeesThis>,
    ) -> *mut CtorSeesThis {
        let _a0 = (_a0.as_ptr() as *mut CtorSeesThis);
        return &mut (*this);
    }
}
impl Default for CtorSeesThis {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CtorSeesThis = <CtorSeesThis>::zero_init();
                <CtorSeesThis as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct HasCtorSeesThis {
    pub x: CtorSeesThis,
    pub v: Vec<i32>,
}
impl ConstructibleFromUnsafe<()> for HasCtorSeesThis {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <CtorSeesThis as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).x, ());
        (&raw mut (*this).v).write(Vec::new());
    }
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, copy_assign, move_assign)]
pub struct InitsCtorSeesThis {
    pub x: CtorSeesThis,
    pub y: CtorSeesThis,
}
impl ConstructibleFromUnsafe<()> for InitsCtorSeesThis {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <CtorSeesThis as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut (*this).x, (1,));
        <CtorSeesThis as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut (*this).y, (2,));
    }
}
impl Default for InitsCtorSeesThis {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InitsCtorSeesThis = <InitsCtorSeesThis>::zero_init();
                <InitsCtorSeesThis as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct OutOfLineDefaulted {
    pub x: CtorSeesThis,
    pub v: i32,
}
impl OutOfLineDefaulted {
    pub unsafe fn construct(this: *mut Self) {
        <CtorSeesThis as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).x, ());
        (&raw mut (*this).v).write(1);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for OutOfLineDefaulted {
    unsafe fn constructor(this: *mut Self, (_a0,): (LvalueRefUnsafe<Const<OutOfLineDefaulted>>,)) {
        let _a0 = (_a0.as_ptr() as *const OutOfLineDefaulted);
        <CtorSeesThis as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<CtorSeesThis>>,)>>::constructor(&raw mut (*this).x, (LvalueRefUnsafe::bind(& ( * _a0 ) . x ),)) ;
        (&raw mut (*this).v).write((*_a0).v);
    }
}
impl CopyConstructibleUnsafe for OutOfLineDefaulted {}
impl ConvertibleToUnsafe<OutOfLineDefaulted> for LvalueRefUnsafe<Const<OutOfLineDefaulted>> {}
impl ConstructibleFromUnsafe<()> for OutOfLineDefaulted {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe {
            OutOfLineDefaulted::construct(this);
        }
    }
}
impl Default for OutOfLineDefaulted {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OutOfLineDefaulted = <OutOfLineDefaulted>::zero_init();
                OutOfLineDefaulted::construct(&raw mut __v);
                __v
            }
        }
    }
}
impl OutOfLineDefaulted {}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct OutOfLineAssign {
    pub s: SeesThis,
    pub v: i32,
    pub w: Vec<i32>,
}
impl ConstructibleFromUnsafe<()> for OutOfLineAssign {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <SeesThis as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).s, ());
        (&raw mut (*this).v).write(1);
        (&raw mut (*this).w).write(Vec::new());
    }
}
impl Default for OutOfLineAssign {
    fn default() -> Self {
        unsafe {
            OutOfLineAssign {
                s: <SeesThis>::default(),
                v: 1,
                w: Default::default(),
            }
        }
    }
}
impl CopyAssignableUnsafe for OutOfLineAssign {
    unsafe fn copy_assign(
        this: *mut Self,
        _a0: LvalueRefUnsafe<Const<OutOfLineAssign>>,
    ) -> *mut OutOfLineAssign {
        let _a0 = (_a0.as_ptr() as *const OutOfLineAssign);
        (unsafe {
            let _arg0: *const SeesThis = &(*_a0).s;
            assign_unsafe!((*this).s = *_arg0)
        });
        (*this).v = (*_a0).v;
        {
            CopyAssignableUnsafe::copy_assign(&raw mut (*this).w, LvalueRefUnsafe::bind(&(*_a0).w));
        };
        return &mut (*this);
    }
}
impl MoveAssignableUnsafe for OutOfLineAssign {
    unsafe fn move_assign(
        this: *mut Self,
        _a0: RvalueRefUnsafe<OutOfLineAssign>,
    ) -> *mut OutOfLineAssign {
        let _a0 = (_a0.as_ptr() as *mut OutOfLineAssign);
        (unsafe {
            let _arg0: *mut SeesThis = &mut (*_a0).s;
            assign_unsafe!((*this).s = RvalueRefUnsafe(*_arg0))
        });
        (*this).v = (*_a0).v;
        {
            (*this).w = std::mem::take(&mut (*_a0).w);
        };
        return &mut (*this);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, Explicit, (i32,), (1,));
    let mut b: Explicit = a.clone();
    let _dtor_b = std::mem::DropGuard::new(&raw mut b, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
    });
    let mut c: Explicit = a.clone();
    let _dtor_c = std::mem::DropGuard::new(&raw mut c, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
    });
    let mut d: Explicit = a.clone();
    let _dtor_d = std::mem::DropGuard::new(&raw mut d, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
    });
    assert!(
        ((unsafe { same_0(&b, &a,) }) && (unsafe { same_0(&c, &a,) }))
            && (unsafe { same_0(&d, &a,) })
    );
    object_unsafe!(e, Explicit, (i32,), (2,));
    object_unsafe!(f, Explicit, (i32,), (3,));
    assign_unsafe!(e = b);
    assign_unsafe!(f = RvalueRefUnsafe(c));
    assert!((unsafe { same_0(&e, &b,) }) && (unsafe { same_0(&f, &c,) }));
    object_unsafe!(g, Explicit, (i32,), (4,));
    assign_unsafe!(g = (*assign_unsafe!(e = f)));
    assert!((unsafe { same_0(&g, &f,) }) && (unsafe { same_0(&e, &f,) }));
    let mut i: Implicit = Implicit {
        v: 5,
        inner: Inner { x: 50 },
        arr: [5, 6],
    };
    let mut j: Implicit = i;
    let mut k: Implicit = i;
    assert!((((j.v) == (5)) && ((j.inner.x) == (50))) && ((j.arr[(1) as usize]) == (6)));
    assert!(((i.v) == (5)) && ((k.v) == (5)));
    let mut l: Implicit = Implicit {
        v: 0,
        inner: Inner { x: 0 },
        arr: [0, 0],
    };
    l = j;
    assert!((((l.v) == (5)) && ((l.inner.x) == (50))) && ((l.arr[(0) as usize]) == (5)));
    let mut vec_: Vec<Explicit> = Vec::new();
    vec_.push_copied(&mut b);
    match ((&mut {
        let mut __v: Explicit = <Explicit>::zero_init();
        <Explicit as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (9,));
        __v
    } as *mut Explicit),)
    {
        (__tmp_0,) => vec_.push_moved(__tmp_0),
    };
    assert!(((vec_[(0_usize)].v) == (1)) && ((vec_[(1_usize)].v) == (9)));
    object_unsafe!(m, DefaultCopyUserMove, (i32,), (7,));
    let mut m1: DefaultCopyUserMove = m;
    object_unsafe!(
        m2,
        DefaultCopyUserMove = <RvalueRefUnsafe<DefaultCopyUserMove>>::bind(&mut m)
    );
    assert!((((m1.v) == (7)) && ((m2.v) == (7))) && ((m.v) == (0)));
    object_unsafe!(m3, DefaultCopyUserMove, (i32,), (1,));
    object_unsafe!(m4, DefaultCopyUserMove, (i32,), (1,));
    assign_unsafe!(m3 = m1);
    assign_unsafe!(m4 = RvalueRefUnsafe(m1));
    assert!((((m3.v) == (7)) && ((m4.v) == (7))) && ((m1.v) == (0)));
    object_unsafe!(u, UserCopyDefaultMove, (i32,), (8,));
    object_unsafe!(
        u1,
        UserCopyDefaultMove = <LvalueRefUnsafe<Const<UserCopyDefaultMove>>>::bind(&u)
    );
    object_unsafe!(
        u2,
        UserCopyDefaultMove = <RvalueRefUnsafe<UserCopyDefaultMove>>::bind(&mut u)
    );
    assert!((((u1.v) == (108)) && ((u2.v) == (8))) && ((u.v) == (8)));
    object_unsafe!(u3, UserCopyDefaultMove, (i32,), (1,));
    object_unsafe!(u4, UserCopyDefaultMove, (i32,), (1,));
    assign_unsafe!(u3 = u2);
    assign_unsafe!(u4 = RvalueRefUnsafe(u2));
    assert!(((u3.v) == (108)) && ((u4.v) == (8)));
    object_unsafe!(p, Buffer, (i32,), (3,));
    object_unsafe!(q, Buffer = <RvalueRefUnsafe<Buffer>>::bind(&mut p));
    assert!(
        ((((q.n) == (3)) && ((q.data.len()) == (3_usize))) && ((q.data[(2_usize)]) == (3)))
            && (p.data.is_empty())
    );
    object_unsafe!(r, Buffer, (i32,), (1,));
    assign_unsafe!(r = RvalueRefUnsafe(q));
    assert!(
        ((((r.n) == (3)) && ((r.data.len()) == (3_usize))) && ((r.arr[(1) as usize]) == (4)))
            && (q.data.is_empty())
    );
    assert!(
        (((r.rows.len()) == (1_usize)) && ((r.rows[(0_usize)].len()) == (3_usize)))
            && (q.rows.is_empty())
    );
    let mut bufs: Vec<Buffer> = Vec::new();
    bufs.push_moved(&mut r);
    {
        let mut __tmp_1 = {
            {
                let mut __v: Buffer = <Buffer>::zero_init();
                <Buffer as ConstructibleFromUnsafe<(RvalueRefUnsafe<Buffer>,)>>::constructor(
                    &raw mut __v,
                    (RvalueRefUnsafe::bind(&mut bufs[(0_usize)]),),
                );
                __v
            }
        };
        bufs.push_mut(__tmp_1)
    };
    assert!(
        (((bufs[(1_usize)].n) == (3)) && ((bufs[(1_usize)].data.len()) == (3_usize)))
            && (bufs[(0_usize)].data.is_empty())
    );
    object_unsafe!(o1, Owner);
    {
        let mut __tmp_2: i32 = 5;
        o1.data.push_moved(&mut __tmp_2)
    };
    o1.n = 5;
    o1.arr[(0) as usize] = 5;
    o1.arr[(1) as usize] = 6;
    {
        let mut __tmp_3 = { (Box::leak(Box::new(7)) as *mut i32) };
        o1.p = if __tmp_3.is_null() {
            None
        } else {
            Some(Box::from_raw(__tmp_3))
        }
    };
    object_unsafe!(o2, Owner = <RvalueRefUnsafe<Owner>>::bind(&mut o1));
    assert!(
        ((((o2.n) == (5)) && ((o2.data.len()) == (1_usize))) && ((o2.arr[(1) as usize]) == (6)))
            && ((*o2
                .p
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                == (7))
    );
    assert!(
        (o1.data.is_empty())
            && ((o1
                .p
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null())
    );
    object_unsafe!(o3, Owner);
    assign_unsafe!(o3 = RvalueRefUnsafe(o2));
    assert!(
        ((((o3.n) == (5)) && ((o3.data[(0_usize)]) == (5))) && ((o3.arr[(0) as usize]) == (5)))
            && ((*o3
                .p
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                == (7))
    );
    assert!(
        (o2.data.is_empty())
            && ((o2
                .p
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null())
    );
    let mut c1: Copyable = Copyable {
        data: Vec::from([1, 2]),
    };
    let mut c2: Copyable = c1.clone();
    object_unsafe!(c3, Copyable = <RvalueRefUnsafe<Copyable>>::bind(&mut c1));
    assert!(((c2.data.len()) == (2_usize)) && ((c3.data.len()) == (2_usize)));
    assert!(c1.data.is_empty());
    object_unsafe!(c4, Copyable);
    assign_unsafe!(c4 = RvalueRefUnsafe(c3));
    assert!(((c4.data[(1_usize)]) == (2)) && (c3.data.is_empty()));
    object_unsafe!(h1, Holder, (i32,), (4,));
    {
        let mut __tmp_4 = { (Box::leak(Box::new(9)) as *mut i32) };
        h1.p = if __tmp_4.is_null() {
            None
        } else {
            Some(Box::from_raw(__tmp_4))
        }
    };
    object_unsafe!(h2, Holder = <RvalueRefUnsafe<Holder>>::bind(&mut h1));
    assert!(
        ((((h2.inner.x) == (4)) && ((h2.e.v) == (4)))
            && ((*h2
                .p
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                == (9)))
            && ((h1
                .p
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null())
    );
    object_unsafe!(h3, Holder, (i32,), (1,));
    assign_unsafe!(h3 = RvalueRefUnsafe(h2));
    assert!(
        ((((h3.inner.x) == (4)) && ((h3.e.arr[(1) as usize]) == (5)))
            && ((*h3
                .p
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
                == (9)))
            && ((h2
                .p
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut i32))
            .is_null())
    );
    object_unsafe!(t1, HasSeesThis);
    object_unsafe!(t2, HasSeesThis);
    object_unsafe!(t3, HasSeesThis);
    assign_unsafe!(t2 = RvalueRefUnsafe(t1));
    assert!(((t2.s.self_) == (&mut t2.s as *mut SeesThis)));
    assign_unsafe!(t3 = t2);
    assert!(((t3.s.self_) == (&mut t3.s as *mut SeesThis)));
    object_unsafe!(k1, HasCounted);
    object_unsafe!(k2, HasCounted, RvalueRefUnsafe::bind(&mut k1));
    assert!(((k2.c.moves) == (1)));
    object_unsafe!(k3, HasCounted);
    assign_unsafe!(k3 = RvalueRefUnsafe(k2));
    assert!(((k3.c.moves) == (2)));
    {
        object_unsafe!(d, CtorSeesThis);
        assert!(((d.self_) == (&mut d as *mut CtorSeesThis)));
        object_unsafe!(e, CtorSeesThis, LvalueRefUnsafe::bind(&d));
        assert!(((e.self_) == (&mut e as *mut CtorSeesThis)));
        object_unsafe!(f, CtorSeesThis, (i32,), (3,));
        assert!(((f.self_) == (&mut f as *mut CtorSeesThis)) && ((f.id) == (3)));
        object_unsafe!(h1, HasCtorSeesThis);
        assert!(((h1.x.self_) == (&mut h1.x as *mut CtorSeesThis)));
        object_unsafe!(h2, HasCtorSeesThis, LvalueRefUnsafe::bind(&h1));
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        object_unsafe!(h3, HasCtorSeesThis, RvalueRefUnsafe::bind(&mut h1));
        assert!(((h3.x.self_) == (&mut h3.x as *mut CtorSeesThis)));
        assign_unsafe!(h2 = RvalueRefUnsafe(h3));
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        assign_unsafe!(h2 = h1);
        assert!(((h2.x.self_) == (&mut h2.x as *mut CtorSeesThis)));
        object_unsafe!(i, InitsCtorSeesThis);
        assert!(((i.x.self_) == (&mut i.x as *mut CtorSeesThis)) && ((i.x.id) == (1)));
        assert!(((i.y.self_) == (&mut i.y as *mut CtorSeesThis)) && ((i.y.id) == (2)));
        let mut p: *mut CtorSeesThis = {
            let __p: *mut CtorSeesThis = Box::leak(Box::new(<CtorSeesThis>::zero_init()));
            <CtorSeesThis as ConstructibleFromUnsafe<(i32,)>>::constructor(__p, (4,));
            __p
        };
        assert!((((*p).self_) == (p)) && (((*p).id) == (4)));
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        object_unsafe!(o1, OutOfLineDefaulted());
        assert!(((o1.v) == (1)) && ((o1.x.self_) == (&mut o1.x as *mut CtorSeesThis)));
        o1.v = 2;
        object_unsafe!(o2, OutOfLineDefaulted, LvalueRefUnsafe::bind(&o1));
        assert!(((o2.v) == (2)) && ((o2.x.self_) == (&mut o2.x as *mut CtorSeesThis)));
        object_unsafe!(a1, OutOfLineAssign);
        object_unsafe!(a2, OutOfLineAssign);
        object_unsafe!(a3, OutOfLineAssign);
        a1.v = 3;
        {
            let mut __tmp_5: i32 = 4;
            a1.w.push_moved(&mut __tmp_5)
        };
        assign_unsafe!(a2 = a1);
        assert!((((a2.v) == (3)) && ((a2.w.len()) == (1_usize))) && ((a1.w.len()) == (1_usize)));
        assert!(((a2.s.self_) == (&mut a2.s as *mut SeesThis)));
        assign_unsafe!(a3 = RvalueRefUnsafe(a2));
        assert!(
            (((a3.v) == (3)) && ((a3.w.len()) == (1_usize)))
                && ((a3.s.self_) == (&mut a3.s as *mut SeesThis))
        );
        let r: *mut OutOfLineAssign = &mut (*assign_unsafe!(a1 = a3));
        assert!(((r) == (&mut a1 as *mut OutOfLineAssign)));
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
