extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
pub struct p1_default_member_initializer_names_object_Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<p1_default_member_initializer_names_object_Holder>,
    #[offset(8)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p1_default_member_initializer_names_object_Holder {
    fn constructor(this: Ptr<Self>, (mut value,): (i32,)) {
        field!(this, self_).write((this).clone());
        field!(this, value).write(value);
        assert!((this.with(|__s| __s.self_.clone()) == this));
        assert!(({ this.with(|__s| __s.self_.clone()).with(|__s| __s.value) } == { value }));
    }
}
impl ConvertibleTo<p1_default_member_initializer_names_object_Holder> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)>
    for p1_default_member_initializer_names_object_Holder
{
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p1_default_member_initializer_names_object_Holder as ConstructibleFrom<(i32 ,)>>::constructor(this, (copy_constructed(src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<p1_default_member_initializer_names_object_Holder> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p1_default_member_initializer_names_object_Holder {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p1_default_member_initializer_names_object_Holder as ConstructibleFrom<(i32 ,)>>::constructor(this, (move_constructed(&src.as_pointer()),))
        }
    }
}
impl ConvertibleTo<p1_default_member_initializer_names_object_Holder> for RvalueRef<i32> {}
impl Default for p1_default_member_initializer_names_object_Holder {
    fn default() -> Self {
        { <p1_default_member_initializer_names_object_Holder>::zero_init() }
    }
}
pub fn test_0() {
    object!(
        holder,
        p1_default_member_initializer_names_object_Holder,
        (i32,),
        (4,)
    );
    assert!(({ (*holder.borrow()).value } == 4));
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
    Default,
)]
#[byte_size(16)]
pub struct p1_mem_initializer_names_object_Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<p1_mem_initializer_names_object_Holder>,
    #[offset(8)]
    pub value: i32,
}
impl ConstructibleFrom<(i32,)> for p1_mem_initializer_names_object_Holder {
    fn constructor(this: Ptr<Self>, (mut value,): (i32,)) {
        field!(this, self_).write((this).clone());
        field!(this, value).write(value);
        assert!((this.with(|__s| __s.self_.clone()) == this));
        {
            field!(this.with(|__s| __s.self_.clone()), value).with_mut(|__v| *__v = *__v + 1)
        };
        assert!((this.with(|__s| __s.value) == (value + 1)));
    }
}
impl ConvertibleTo<p1_mem_initializer_names_object_Holder> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for p1_mem_initializer_names_object_Holder {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <p1_mem_initializer_names_object_Holder as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p1_mem_initializer_names_object_Holder> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for p1_mem_initializer_names_object_Holder {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <p1_mem_initializer_names_object_Holder as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<p1_mem_initializer_names_object_Holder> for RvalueRef<i32> {}
pub fn test_1() {
    object!(holder, p1_mem_initializer_names_object_Holder, (i32,), (4,));
    assert!(({ (*holder.borrow()).value } == 5));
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
    Default,
)]
#[byte_size(16)]
pub struct p1_this_is_a_copy_of_the_pointer_Node {
    #[offset(0)]
    pub value: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<p1_this_is_a_copy_of_the_pointer_Node>,
}
impl p1_this_is_a_copy_of_the_pointer_Node {
    pub fn advance(
        this: Ptr<Self>,
        cursor: Ptr<Ptr<p1_this_is_a_copy_of_the_pointer_Node>>,
    ) -> i32 {
        cursor.write(this.with(|__s| __s.next.clone()));
        return this.with(|__s| __s.value);
    }
}
pub fn test_2() {
    let second: Value<p1_this_is_a_copy_of_the_pointer_Node> =
        Rc::new(RefCell::new(p1_this_is_a_copy_of_the_pointer_Node {
            value: 2,
            next: Ptr::<p1_this_is_a_copy_of_the_pointer_Node>::null(),
        }));
    let first: Value<p1_this_is_a_copy_of_the_pointer_Node> =
        Rc::new(RefCell::new(p1_this_is_a_copy_of_the_pointer_Node {
            value: 1,
            next: (second.as_pointer()),
        }));
    let cursor: Value<Ptr<p1_this_is_a_copy_of_the_pointer_Node>> =
        Rc::new(RefCell::new((first.as_pointer())));
    assert!(
        (({
            p1_this_is_a_copy_of_the_pointer_Node::advance(
                { (*cursor.borrow()).clone() },
                cursor.as_pointer(),
            )
        }) == 1)
    );
    assert!(({ ({ (*cursor.borrow()).clone() } == { (second.as_pointer()) }) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
