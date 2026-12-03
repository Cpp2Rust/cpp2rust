extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    let mut value: i32 = 1;
    let mut forwarded: i32 = value;
    assert!(((forwarded) == (1)));
    let lvalue: *mut i32 = &mut value;
    (*lvalue) = 2;
    assert!(((value) == (2)));
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct p6_forward_like_Movable {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p6_forward_like_Movable {
    unsafe fn constructor(this: *mut Self, (mut value,): (i32,)) {
        (&raw mut (*this).value).write(value);
    }
}
impl ConvertibleToUnsafe<p6_forward_like_Movable> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for p6_forward_like_Movable {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p6_forward_like_Movable as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p6_forward_like_Movable> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p6_forward_like_Movable {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p6_forward_like_Movable as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p6_forward_like_Movable> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for p6_forward_like_Movable {
    unsafe fn constructor(
        this: *mut Self,
        (other,): (LvalueRefUnsafe<Const<p6_forward_like_Movable>>,),
    ) {
        let other = (other.as_ptr() as *const p6_forward_like_Movable);
        (&raw mut (*this).value).write((*other).value);
    }
}
impl CopyConstructibleUnsafe for p6_forward_like_Movable {}
impl ConvertibleToUnsafe<p6_forward_like_Movable>
    for LvalueRefUnsafe<Const<p6_forward_like_Movable>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for p6_forward_like_Movable {
    unsafe fn constructor(this: *mut Self, (other,): (RvalueRefUnsafe<p6_forward_like_Movable>,)) {
        let other = (other.as_ptr() as *mut p6_forward_like_Movable);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
impl MoveConstructibleUnsafe for p6_forward_like_Movable {}
impl ConvertibleToUnsafe<p6_forward_like_Movable> for RvalueRefUnsafe<p6_forward_like_Movable> {}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe)]
#[memberwise(copy_constructor, move_constructor)]
pub struct p6_forward_like_Holder {
    pub member: p6_forward_like_Movable,
}
impl ConstructibleFromUnsafe<()> for p6_forward_like_Holder {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <p6_forward_like_Movable as ConstructibleFromUnsafe<(i32,)>>::constructor(
            &raw mut (*this).member,
            (1,),
        );
    }
}
impl Default for p6_forward_like_Holder {
    fn default() -> Self {
        unsafe {
            p6_forward_like_Holder {
                member: {
                    let mut __v: p6_forward_like_Movable = <p6_forward_like_Movable>::zero_init();
                    <p6_forward_like_Movable as ConstructibleFromUnsafe<(i32,)>>::constructor(
                        &raw mut __v,
                        (1,),
                    );
                    __v
                },
            }
        }
    }
}
pub unsafe fn take_1(__return: *mut p6_forward_like_Movable, self_: *mut p6_forward_like_Holder) {
    <p6_forward_like_Movable as ConstructibleFromUnsafe<(
        LvalueRefUnsafe<Const<p6_forward_like_Movable>>,
    )>>::constructor(__return, (LvalueRefUnsafe::bind(&(*self_).member),));
    return;
}
pub unsafe fn take_2(__return: *mut p6_forward_like_Movable, self_: *mut p6_forward_like_Holder) {
    <p6_forward_like_Movable as ConstructibleFromUnsafe<(
        RvalueRefUnsafe<p6_forward_like_Movable>,
    )>>::constructor(__return, (RvalueRefUnsafe::bind(&mut (*self_).member),));
    return;
}
pub unsafe fn test_3() {
    object_unsafe!(holder, p6_forward_like_Holder);
    object_unsafe!(copied, p6_forward_like_Movable, |copied| (unsafe {
        take_1(copied, &mut holder)
    }));
    assert!(((copied.value) == (1)) && ((holder.member.value) == (1)));
    object_unsafe!(moved, p6_forward_like_Movable, |moved| (unsafe {
        take_2(moved, &mut holder)
    }));
    assert!(((moved.value) == (1)) && ((holder.member.value) == (0)));
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct p9_move_Movable {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p9_move_Movable {
    unsafe fn constructor(this: *mut Self, (mut value,): (i32,)) {
        (&raw mut (*this).value).write(value);
    }
}
impl ConvertibleToUnsafe<p9_move_Movable> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for p9_move_Movable {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p9_move_Movable as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p9_move_Movable> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p9_move_Movable {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p9_move_Movable as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p9_move_Movable> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for p9_move_Movable {
    unsafe fn constructor(this: *mut Self, (other,): (RvalueRefUnsafe<p9_move_Movable>,)) {
        let other = (other.as_ptr() as *mut p9_move_Movable);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
impl MoveConstructibleUnsafe for p9_move_Movable {}
impl ConvertibleToUnsafe<p9_move_Movable> for RvalueRefUnsafe<p9_move_Movable> {}
pub unsafe fn test_4() {
    let mut number: i32 = 1;
    let mut moved: i32 = number;
    assert!(((moved) == (1)) && ((number) == (1)));
    let mut target: i32 = 2;
    let mut pointer: *mut i32 = (&mut target as *mut i32);
    let mut moved_pointer: *mut i32 = pointer;
    assert!(
        ((moved_pointer) == (&mut target as *mut i32)) && ((pointer) == (&mut target as *mut i32))
    );
    object_unsafe!(source, p9_move_Movable, (i32,), (3,));
    object_unsafe!(
        destination,
        p9_move_Movable = <RvalueRefUnsafe<p9_move_Movable>>::bind(&mut source)
    );
    assert!(((destination.value) == (3)) && ((source.value) == (0)));
    let mut strings: Vec<Vec<libc::c_char>> = Vec::new();
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"text".as_ptr(),
        (0..).take_while(|&i| *c"text".as_ptr().add(i) != 0).count() + 1,
    )
    .to_vec();
    strings.push_moved(&mut text);
    assert!(
        strings[(0_usize)] == {
            std::slice::from_raw_parts(
                c"text".as_ptr(),
                (0..).take_while(|&i| *c"text".as_ptr().add(i) != 0).count() + 1,
            )
            .to_vec()
        }
    );
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe)]
pub struct p10_forward_in_template_A {
    pub value: i32,
    pub copies: i32,
    pub moves: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p10_forward_in_template_A {
    unsafe fn constructor(this: *mut Self, (mut value,): (i32,)) {
        (&raw mut (*this).value).write(value);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write(0);
    }
}
impl ConvertibleToUnsafe<p10_forward_in_template_A> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for p10_forward_in_template_A {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p10_forward_in_template_A as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p10_forward_in_template_A> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p10_forward_in_template_A {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p10_forward_in_template_A as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p10_forward_in_template_A> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for p10_forward_in_template_A {
    unsafe fn constructor(
        this: *mut Self,
        (other,): (LvalueRefUnsafe<Const<p10_forward_in_template_A>>,),
    ) {
        let other = (other.as_ptr() as *const p10_forward_in_template_A);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).copies).write((((*other).copies) + (1)));
        (&raw mut (*this).moves).write(0);
    }
}
impl CopyConstructibleUnsafe for p10_forward_in_template_A {}
impl ConvertibleToUnsafe<p10_forward_in_template_A>
    for LvalueRefUnsafe<Const<p10_forward_in_template_A>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for p10_forward_in_template_A {
    unsafe fn constructor(
        this: *mut Self,
        (other,): (RvalueRefUnsafe<p10_forward_in_template_A>,),
    ) {
        let other = (other.as_ptr() as *mut p10_forward_in_template_A);
        (&raw mut (*this).value).write((*other).value);
        (&raw mut (*this).copies).write(0);
        (&raw mut (*this).moves).write((((*other).moves) + (1)));
        (*other).value = 0;
    }
}
impl MoveConstructibleUnsafe for p10_forward_in_template_A {}
impl ConvertibleToUnsafe<p10_forward_in_template_A> for RvalueRefUnsafe<p10_forward_in_template_A> {}
impl Default for p10_forward_in_template_A {
    fn default() -> Self {
        unsafe { <p10_forward_in_template_A>::zero_init() }
    }
}
pub unsafe fn make_5(
    __return: *mut p10_forward_in_template_A,
    source: *mut p10_forward_in_template_A,
) {
    <p10_forward_in_template_A as ConstructibleFromUnsafe<(
        LvalueRefUnsafe<Const<p10_forward_in_template_A>>,
    )>>::constructor(__return, (LvalueRefUnsafe::bind(source),));
    return;
}
pub unsafe fn make_6(
    __return: *mut p10_forward_in_template_A,
    source: *mut p10_forward_in_template_A,
) {
    <p10_forward_in_template_A as ConstructibleFromUnsafe<(
        RvalueRefUnsafe<p10_forward_in_template_A>,
    )>>::constructor(__return, (RvalueRefUnsafe::bind(source),));
    return;
}
pub unsafe fn test_7() {
    object_unsafe!(a, p10_forward_in_template_A, (i32,), (1,));
    object_unsafe!(copied, p10_forward_in_template_A, |copied| (unsafe {
        make_5(copied, &mut a)
    }));
    assert!((((copied.value) == (1)) && ((copied.copies) == (1))) && ((copied.moves) == (0)));
    assert!(((a.value) == (1)));
    object_unsafe!(moved, p10_forward_in_template_A, |moved| (unsafe {
        make_6(moved, &mut a)
    }));
    assert!((((moved.value) == (1)) && ((moved.copies) == (0))) && ((moved.moves) == (1)));
    assert!(((a.value) == (0)));
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct p11_move_if_noexcept_NoexceptMove {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p11_move_if_noexcept_NoexceptMove {
    unsafe fn constructor(this: *mut Self, (mut value,): (i32,)) {
        (&raw mut (*this).value).write(value);
    }
}
impl ConvertibleToUnsafe<p11_move_if_noexcept_NoexceptMove> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for p11_move_if_noexcept_NoexceptMove {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p11_move_if_noexcept_NoexceptMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p11_move_if_noexcept_NoexceptMove> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p11_move_if_noexcept_NoexceptMove {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p11_move_if_noexcept_NoexceptMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p11_move_if_noexcept_NoexceptMove> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
    for p11_move_if_noexcept_NoexceptMove
{
    unsafe fn constructor(
        this: *mut Self,
        (other,): (LvalueRefUnsafe<Const<p11_move_if_noexcept_NoexceptMove>>,),
    ) {
        let other = (other.as_ptr() as *const p11_move_if_noexcept_NoexceptMove);
        (&raw mut (*this).value).write((*other).value);
    }
}
impl CopyConstructibleUnsafe for p11_move_if_noexcept_NoexceptMove {}
impl ConvertibleToUnsafe<p11_move_if_noexcept_NoexceptMove>
    for LvalueRefUnsafe<Const<p11_move_if_noexcept_NoexceptMove>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for p11_move_if_noexcept_NoexceptMove {
    unsafe fn constructor(
        this: *mut Self,
        (other,): (RvalueRefUnsafe<p11_move_if_noexcept_NoexceptMove>,),
    ) {
        let other = (other.as_ptr() as *mut p11_move_if_noexcept_NoexceptMove);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
impl MoveConstructibleUnsafe for p11_move_if_noexcept_NoexceptMove {}
impl ConvertibleToUnsafe<p11_move_if_noexcept_NoexceptMove>
    for RvalueRefUnsafe<p11_move_if_noexcept_NoexceptMove>
{
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, Default)]
pub struct p11_move_if_noexcept_ThrowingMove {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p11_move_if_noexcept_ThrowingMove {
    unsafe fn constructor(this: *mut Self, (mut value,): (i32,)) {
        (&raw mut (*this).value).write(value);
    }
}
impl ConvertibleToUnsafe<p11_move_if_noexcept_ThrowingMove> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for p11_move_if_noexcept_ThrowingMove {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p11_move_if_noexcept_ThrowingMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p11_move_if_noexcept_ThrowingMove> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p11_move_if_noexcept_ThrowingMove {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p11_move_if_noexcept_ThrowingMove as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p11_move_if_noexcept_ThrowingMove> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
    for p11_move_if_noexcept_ThrowingMove
{
    unsafe fn constructor(
        this: *mut Self,
        (other,): (LvalueRefUnsafe<Const<p11_move_if_noexcept_ThrowingMove>>,),
    ) {
        let other = (other.as_ptr() as *const p11_move_if_noexcept_ThrowingMove);
        (&raw mut (*this).value).write((*other).value);
    }
}
impl CopyConstructibleUnsafe for p11_move_if_noexcept_ThrowingMove {}
impl ConvertibleToUnsafe<p11_move_if_noexcept_ThrowingMove>
    for LvalueRefUnsafe<Const<p11_move_if_noexcept_ThrowingMove>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for p11_move_if_noexcept_ThrowingMove {
    unsafe fn constructor(
        this: *mut Self,
        (other,): (RvalueRefUnsafe<p11_move_if_noexcept_ThrowingMove>,),
    ) {
        let other = (other.as_ptr() as *mut p11_move_if_noexcept_ThrowingMove);
        (&raw mut (*this).value).write((*other).value);
        (*other).value = 0;
    }
}
impl MoveConstructibleUnsafe for p11_move_if_noexcept_ThrowingMove {}
impl ConvertibleToUnsafe<p11_move_if_noexcept_ThrowingMove>
    for RvalueRefUnsafe<p11_move_if_noexcept_ThrowingMove>
{
}
pub unsafe fn test_8() {
    object_unsafe!(moved_from, p11_move_if_noexcept_NoexceptMove, (i32,), (1,));
    object_unsafe!(
        moved,
        p11_move_if_noexcept_NoexceptMove,
        RvalueRefUnsafe::bind(&mut moved_from)
    );
    assert!(((moved.value) == (1)) && ((moved_from.value) == (0)));
    object_unsafe!(copied_from, p11_move_if_noexcept_ThrowingMove, (i32,), (2,));
    object_unsafe!(
        copied,
        p11_move_if_noexcept_ThrowingMove,
        LvalueRefUnsafe::bind(&copied_from)
    );
    assert!(((copied.value) == (2)) && ((copied_from.value) == (2)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_0() });
    (unsafe { test_3() });
    (unsafe { test_4() });
    (unsafe { test_7() });
    (unsafe { test_8() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
