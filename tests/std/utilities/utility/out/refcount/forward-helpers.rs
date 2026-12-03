extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0() {
    let value: Value<i32> = Rc::new(RefCell::new(1));
    let mut forwarded: i32 = (*value.borrow());
    assert!((forwarded == 1));
    let lvalue: Ptr<i32> = value.as_pointer();
    lvalue.write(2);
    assert!(({ ((*value.borrow()) == 2) }));
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(4)]
pub struct p6_forward_like_Movable {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p6_forward_like_Movable {
    fn constructor(this: Ptr<Self>, (mut value,): (i32,)) {
        field!(this, value).write(value);
    }
}
impl ConvertibleTo<p6_forward_like_Movable> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p6_forward_like_Movable {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p6_forward_like_Movable as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p6_forward_like_Movable> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p6_forward_like_Movable {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p6_forward_like_Movable as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p6_forward_like_Movable> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for p6_forward_like_Movable {
    fn constructor(this: Ptr<Self>, (other,): (LvalueRef<Const<p6_forward_like_Movable>>,)) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
    }
}
impl CopyConstructible for p6_forward_like_Movable {}
impl ConvertibleTo<p6_forward_like_Movable> for LvalueRef<Const<p6_forward_like_Movable>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for p6_forward_like_Movable {
    fn constructor(this: Ptr<Self>, (other,): (RvalueRef<p6_forward_like_Movable>,)) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl MoveConstructible for p6_forward_like_Movable {}
impl ConvertibleTo<p6_forward_like_Movable> for RvalueRef<p6_forward_like_Movable> {}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise)]
#[memberwise(copy_constructor, move_constructor)]
#[byte_size(4)]
pub struct p6_forward_like_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub member: p6_forward_like_Movable,
}
impl ConstructibleFrom<()> for p6_forward_like_Holder {
    fn constructor(this: Ptr<Self>, _: ()) {
        <p6_forward_like_Movable as ConstructibleFrom<(i32,)>>::constructor(
            field_ptr!(this, member),
            (1,),
        );
    }
}
impl Default for p6_forward_like_Holder {
    fn default() -> Self {
        {
            p6_forward_like_Holder {
                member: {
                    let __v: Value<p6_forward_like_Movable> =
                        Rc::new(RefCell::new(<p6_forward_like_Movable>::zero_init()));
                    <p6_forward_like_Movable as ConstructibleFrom<(i32,)>>::constructor(
                        __v.as_pointer(),
                        (1,),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            }
        }
    }
}
pub fn take_1(__return: Ptr<p6_forward_like_Movable>, self_: Ptr<p6_forward_like_Holder>) {
    <p6_forward_like_Movable as ConstructibleFrom<(LvalueRef<Const<p6_forward_like_Movable>>,)>>::constructor(__return.clone(), (LvalueRef::bind(field_ptr!(self_ , member) ),)) ;
    return;
}
pub fn take_2(__return: Ptr<p6_forward_like_Movable>, self_: Ptr<p6_forward_like_Holder>) {
    <p6_forward_like_Movable as ConstructibleFrom<(RvalueRef<p6_forward_like_Movable>,)>>::constructor(__return.clone(), (RvalueRef::bind(field_ptr!(self_ , member) ),)) ;
    return;
}
pub fn test_3() {
    object!(holder, p6_forward_like_Holder);
    object!(copied, p6_forward_like_Movable, |copied| ({
        take_1(Ptr::clone(&copied.clone()), holder.as_pointer())
    }));
    assert!(({ (*copied.borrow()).value } == 1) && ({ (*holder.borrow()).member.value } == 1));
    object!(moved, p6_forward_like_Movable, |moved| ({
        take_2(Ptr::clone(&moved.clone()), holder.as_pointer())
    }));
    assert!(({ (*moved.borrow()).value } == 1) && ({ (*holder.borrow()).member.value } == 0));
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(4)]
pub struct p9_move_Movable {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p9_move_Movable {
    fn constructor(this: Ptr<Self>, (mut value,): (i32,)) {
        field!(this, value).write(value);
    }
}
impl ConvertibleTo<p9_move_Movable> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p9_move_Movable {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p9_move_Movable as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p9_move_Movable> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p9_move_Movable {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p9_move_Movable as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p9_move_Movable> for RvalueRef<i32> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for p9_move_Movable {
    fn constructor(this: Ptr<Self>, (other,): (RvalueRef<p9_move_Movable>,)) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl MoveConstructible for p9_move_Movable {}
impl ConvertibleTo<p9_move_Movable> for RvalueRef<p9_move_Movable> {}
pub fn test_4() {
    let mut number: i32 = 1;
    let mut moved: i32 = number;
    assert!((moved == 1) && (number == 1));
    let target: Value<i32> = Rc::new(RefCell::new(2));
    let mut pointer: Ptr<i32> = (target.as_pointer());
    let mut moved_pointer: Ptr<i32> = (pointer).clone();
    assert!(
        ({ (moved_pointer).clone() } == { (target.as_pointer()) })
            && ({ (pointer).clone() } == { (target.as_pointer()) })
    );
    object!(source, p9_move_Movable, (i32,), (3,));
    object!(
        destination,
        p9_move_Movable = <RvalueRef<p9_move_Movable>>::bind(source.as_pointer())
    );
    assert!(({ (*destination.borrow()).value } == 3) && ({ (*source.borrow()).value } == 0));
    let strings: Value<Vec<Vec<i8>>> = Rc::new(RefCell::new(Vec::new()));
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"text").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    MoveConstructible::push_moved(&strings.as_pointer(), text.as_pointer());
    assert!(
        ({
            match (strings.decay().offset(0_usize),) {
                (__tmp_0,) => Ptr::<i8>::from_string_literal(b"text").with_c_str(|__s| {
                    (*__tmp_0.upgrade().deref())
                        [..(*__tmp_0.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }
        })
    );
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable)]
#[byte_size(12)]
pub struct p10_forward_in_template_A {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl ConstructibleFrom<(i32,)> for p10_forward_in_template_A {
    fn constructor(this: Ptr<Self>, (mut value,): (i32,)) {
        field!(this, value).write(value);
        field!(this, copies).write(0);
        field!(this, moves).write(0);
    }
}
impl ConvertibleTo<p10_forward_in_template_A> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p10_forward_in_template_A {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p10_forward_in_template_A as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p10_forward_in_template_A> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p10_forward_in_template_A {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p10_forward_in_template_A as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p10_forward_in_template_A> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for p10_forward_in_template_A {
    fn constructor(this: Ptr<Self>, (other,): (LvalueRef<Const<p10_forward_in_template_A>>,)) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, copies).write((other.with(|__s| __s.copies) + 1));
        field!(this, moves).write(0);
    }
}
impl CopyConstructible for p10_forward_in_template_A {}
impl ConvertibleTo<p10_forward_in_template_A> for LvalueRef<Const<p10_forward_in_template_A>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for p10_forward_in_template_A {
    fn constructor(this: Ptr<Self>, (other,): (RvalueRef<p10_forward_in_template_A>,)) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(this, copies).write(0);
        field!(this, moves).write((other.with(|__s| __s.moves) + 1));
        field!(other, value).write(0);
    }
}
impl MoveConstructible for p10_forward_in_template_A {}
impl ConvertibleTo<p10_forward_in_template_A> for RvalueRef<p10_forward_in_template_A> {}
impl Default for p10_forward_in_template_A {
    fn default() -> Self {
        { <p10_forward_in_template_A>::zero_init() }
    }
}
pub fn make_5(__return: Ptr<p10_forward_in_template_A>, source: Ptr<p10_forward_in_template_A>) {
    <p10_forward_in_template_A as ConstructibleFrom<(
        LvalueRef<Const<p10_forward_in_template_A>>,
    )>>::constructor(__return.clone(), (LvalueRef::bind((source).clone()),));
    return;
}
pub fn make_6(__return: Ptr<p10_forward_in_template_A>, source: Ptr<p10_forward_in_template_A>) {
    <p10_forward_in_template_A as ConstructibleFrom<(RvalueRef<p10_forward_in_template_A>,)>>::constructor(__return.clone(), (RvalueRef::bind((source ).clone() ),)) ;
    return;
}
pub fn test_7() {
    object!(a, p10_forward_in_template_A, (i32,), (1,));
    object!(copied, p10_forward_in_template_A, |copied| ({
        make_5(Ptr::clone(&copied.clone()), a.as_pointer())
    }));
    assert!(
        (({ (*copied.borrow()).value } == 1) && ({ (*copied.borrow()).copies } == 1))
            && ({ (*copied.borrow()).moves } == 0)
    );
    assert!(({ (*a.borrow()).value } == 1));
    object!(moved, p10_forward_in_template_A, |moved| ({
        make_6(Ptr::clone(&moved.clone()), a.as_pointer())
    }));
    assert!(
        (({ (*moved.borrow()).value } == 1) && ({ (*moved.borrow()).copies } == 0))
            && ({ (*moved.borrow()).moves } == 1)
    );
    assert!(({ (*a.borrow()).value } == 0));
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(4)]
pub struct p11_move_if_noexcept_NoexceptMove {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p11_move_if_noexcept_NoexceptMove {
    fn constructor(this: Ptr<Self>, (mut value,): (i32,)) {
        field!(this, value).write(value);
    }
}
impl ConvertibleTo<p11_move_if_noexcept_NoexceptMove> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p11_move_if_noexcept_NoexceptMove {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p11_move_if_noexcept_NoexceptMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p11_move_if_noexcept_NoexceptMove> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p11_move_if_noexcept_NoexceptMove {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p11_move_if_noexcept_NoexceptMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p11_move_if_noexcept_NoexceptMove> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for p11_move_if_noexcept_NoexceptMove {
    fn constructor(
        this: Ptr<Self>,
        (other,): (LvalueRef<Const<p11_move_if_noexcept_NoexceptMove>>,),
    ) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
    }
}
impl CopyConstructible for p11_move_if_noexcept_NoexceptMove {}
impl ConvertibleTo<p11_move_if_noexcept_NoexceptMove>
    for LvalueRef<Const<p11_move_if_noexcept_NoexceptMove>>
{
}
impl ConstructibleFrom<(RvalueRef<Self>,)> for p11_move_if_noexcept_NoexceptMove {
    fn constructor(this: Ptr<Self>, (other,): (RvalueRef<p11_move_if_noexcept_NoexceptMove>,)) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl MoveConstructible for p11_move_if_noexcept_NoexceptMove {}
impl ConvertibleTo<p11_move_if_noexcept_NoexceptMove>
    for RvalueRef<p11_move_if_noexcept_NoexceptMove>
{
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(4)]
pub struct p11_move_if_noexcept_ThrowingMove {
    #[offset(0)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p11_move_if_noexcept_ThrowingMove {
    fn constructor(this: Ptr<Self>, (mut value,): (i32,)) {
        field!(this, value).write(value);
    }
}
impl ConvertibleTo<p11_move_if_noexcept_ThrowingMove> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p11_move_if_noexcept_ThrowingMove {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p11_move_if_noexcept_ThrowingMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p11_move_if_noexcept_ThrowingMove> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p11_move_if_noexcept_ThrowingMove {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p11_move_if_noexcept_ThrowingMove as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p11_move_if_noexcept_ThrowingMove> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for p11_move_if_noexcept_ThrowingMove {
    fn constructor(
        this: Ptr<Self>,
        (other,): (LvalueRef<Const<p11_move_if_noexcept_ThrowingMove>>,),
    ) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
    }
}
impl CopyConstructible for p11_move_if_noexcept_ThrowingMove {}
impl ConvertibleTo<p11_move_if_noexcept_ThrowingMove>
    for LvalueRef<Const<p11_move_if_noexcept_ThrowingMove>>
{
}
impl ConstructibleFrom<(RvalueRef<Self>,)> for p11_move_if_noexcept_ThrowingMove {
    fn constructor(this: Ptr<Self>, (other,): (RvalueRef<p11_move_if_noexcept_ThrowingMove>,)) {
        let other = other.as_pointer();
        field!(this, value).write(other.with(|__s| __s.value));
        field!(other, value).write(0);
    }
}
impl MoveConstructible for p11_move_if_noexcept_ThrowingMove {}
impl ConvertibleTo<p11_move_if_noexcept_ThrowingMove>
    for RvalueRef<p11_move_if_noexcept_ThrowingMove>
{
}
pub fn test_8() {
    object!(moved_from, p11_move_if_noexcept_NoexceptMove, (i32,), (1,));
    object!(
        moved,
        p11_move_if_noexcept_NoexceptMove,
        RvalueRef::bind(moved_from.as_pointer())
    );
    assert!(({ (*moved.borrow()).value } == 1) && ({ (*moved_from.borrow()).value } == 0));
    object!(copied_from, p11_move_if_noexcept_ThrowingMove, (i32,), (2,));
    object!(
        copied,
        p11_move_if_noexcept_ThrowingMove,
        LvalueRef::bind(copied_from.as_pointer())
    );
    assert!(({ (*copied.borrow()).value } == 2) && ({ (*copied_from.borrow()).value } == 2));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_3() });
    ({ test_4() });
    ({ test_7() });
    ({ test_8() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
