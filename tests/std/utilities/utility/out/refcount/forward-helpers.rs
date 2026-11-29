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
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct p6_forward_like_Movable {
    #[offset(0)]
    pub value: i32,
}
impl Clone for p6_forward_like_Movable {
    fn clone(&self) -> Self {
        let __src: Value<p6_forward_like_Movable> =
            Rc::new(RefCell::new(p6_forward_like_Movable {
                value: self.value.clone(),
            }));
        let __v: Value<p6_forward_like_Movable> =
            Rc::new(RefCell::new(<p6_forward_like_Movable>::zero_init()));
        p6_forward_like_MovableImpl::copy_from(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor)]
#[byte_size(4)]
pub struct p6_forward_like_Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub member: p6_forward_like_Movable,
}
impl Default for p6_forward_like_Holder {
    fn default() -> Self {
        {
            p6_forward_like_Holder {
                member: {
                    let __v: Value<p6_forward_like_Movable> =
                        Rc::new(RefCell::new(<p6_forward_like_Movable>::zero_init()));
                    p6_forward_like_MovableImpl::new(&__v.as_pointer(), { 1 });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            }
        }
    }
}
pub fn take_1(self_: Ptr<p6_forward_like_Holder>) -> p6_forward_like_Movable {
    return {
        let __v: Value<p6_forward_like_Movable> =
            Rc::new(RefCell::new(<p6_forward_like_Movable>::zero_init()));
        p6_forward_like_MovableImpl::copy_from(&__v.as_pointer(), { field_ptr!(self_, member) });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn take_2(self_: Ptr<p6_forward_like_Holder>) -> p6_forward_like_Movable {
    return {
        let __v: Value<p6_forward_like_Movable> =
            Rc::new(RefCell::new(<p6_forward_like_Movable>::zero_init()));
        p6_forward_like_MovableImpl::move_from(&__v.as_pointer(), { field_ptr!(self_, member) });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn test_3() {
    let holder: Value<p6_forward_like_Holder> =
        Rc::new(RefCell::new(<p6_forward_like_Holder>::default()));
    let mut copied: p6_forward_like_Movable = ({ take_1(holder.as_pointer()) });
    assert!(({ (copied.value == 1) && ({ (*holder.borrow()).member.value } == 1) }));
    let mut moved: p6_forward_like_Movable = ({ take_2(holder.as_pointer()) });
    assert!(({ (moved.value == 1) && ({ (*holder.borrow()).member.value } == 0) }));
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct p9_move_Movable {
    #[offset(0)]
    pub value: i32,
}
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
    let source: Value<p9_move_Movable> = Rc::new(RefCell::new({
        let __v: Value<p9_move_Movable> = Rc::new(RefCell::new(<p9_move_Movable>::zero_init()));
        p9_move_MovableImpl::new(&__v.as_pointer(), { 3 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut destination: p9_move_Movable = {
        let __v: Value<p9_move_Movable> = Rc::new(RefCell::new(<p9_move_Movable>::zero_init()));
        p9_move_MovableImpl::move_from(&__v.as_pointer(), { source.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!(({ (destination.value == 3) && ({ (*source.borrow()).value } == 0) }));
    let strings: Value<Vec<Vec<i8>>> = Rc::new(RefCell::new(Vec::new()));
    let mut text: Vec<i8> = {
        let mut __bytes = Ptr::<i8>::from_string_literal(b"text").to_c_bytes();
        __bytes.push(0);
        __bytes
    };
    {
        let __a1 = std::mem::replace(&mut text, vec![0]);
        (*strings.borrow_mut()).push(__a1)
    };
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
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, CppFrom)]
#[cpp_from(i32, new, value)]
#[byte_size(12)]
pub struct p10_forward_in_template_A {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl Clone for p10_forward_in_template_A {
    fn clone(&self) -> Self {
        let __src: Value<p10_forward_in_template_A> =
            Rc::new(RefCell::new(p10_forward_in_template_A {
                value: self.value.clone(),
                copies: self.copies.clone(),
                moves: self.moves.clone(),
            }));
        let __v: Value<p10_forward_in_template_A> =
            Rc::new(RefCell::new(<p10_forward_in_template_A>::zero_init()));
        p10_forward_in_template_AImpl::copy_from(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
impl Default for p10_forward_in_template_A {
    fn default() -> Self {
        {
            p10_forward_in_template_A {
                value: 0_i32,
                copies: 0,
                moves: 0,
            }
        }
    }
}
pub fn make_5(source: Ptr<p10_forward_in_template_A>) -> p10_forward_in_template_A {
    return {
        let __v: Value<p10_forward_in_template_A> =
            Rc::new(RefCell::new(<p10_forward_in_template_A>::zero_init()));
        p10_forward_in_template_AImpl::copy_from(&__v.as_pointer(), { (source).clone() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_6(source: Ptr<p10_forward_in_template_A>) -> p10_forward_in_template_A {
    return {
        let __v: Value<p10_forward_in_template_A> =
            Rc::new(RefCell::new(<p10_forward_in_template_A>::zero_init()));
        p10_forward_in_template_AImpl::move_from(&__v.as_pointer(), { (source).clone() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn test_7() {
    let a: Value<p10_forward_in_template_A> = Rc::new(RefCell::new({
        let __v: Value<p10_forward_in_template_A> =
            Rc::new(RefCell::new(<p10_forward_in_template_A>::zero_init()));
        p10_forward_in_template_AImpl::new(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut copied: p10_forward_in_template_A = ({ make_5(a.as_pointer()) });
    assert!(((copied.value == 1) && (copied.copies == 1)) && (copied.moves == 0));
    assert!(({ ({ (*a.borrow()).value } == 1) }));
    let mut moved: p10_forward_in_template_A = ({ make_6(a.as_pointer()) });
    assert!(((moved.value == 1) && (moved.copies == 0)) && (moved.moves == 1));
    assert!(({ ({ (*a.borrow()).value } == 0) }));
}
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct p11_move_if_noexcept_NoexceptMove {
    #[offset(0)]
    pub value: i32,
}
impl Clone for p11_move_if_noexcept_NoexceptMove {
    fn clone(&self) -> Self {
        let __src: Value<p11_move_if_noexcept_NoexceptMove> =
            Rc::new(RefCell::new(p11_move_if_noexcept_NoexceptMove {
                value: self.value.clone(),
            }));
        let __v: Value<p11_move_if_noexcept_NoexceptMove> = Rc::new(RefCell::new(
            <p11_move_if_noexcept_NoexceptMove>::zero_init(),
        ));
        p11_move_if_noexcept_NoexceptMoveImpl::copy_from(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct p11_move_if_noexcept_ThrowingMove {
    #[offset(0)]
    pub value: i32,
}
impl Clone for p11_move_if_noexcept_ThrowingMove {
    fn clone(&self) -> Self {
        let __src: Value<p11_move_if_noexcept_ThrowingMove> =
            Rc::new(RefCell::new(p11_move_if_noexcept_ThrowingMove {
                value: self.value.clone(),
            }));
        let __v: Value<p11_move_if_noexcept_ThrowingMove> = Rc::new(RefCell::new(
            <p11_move_if_noexcept_ThrowingMove>::zero_init(),
        ));
        p11_move_if_noexcept_ThrowingMoveImpl::copy_from(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
pub fn test_8() {
    let moved_from: Value<p11_move_if_noexcept_NoexceptMove> = Rc::new(RefCell::new({
        let __v: Value<p11_move_if_noexcept_NoexceptMove> = Rc::new(RefCell::new(
            <p11_move_if_noexcept_NoexceptMove>::zero_init(),
        ));
        p11_move_if_noexcept_NoexceptMoveImpl::new(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut moved: p11_move_if_noexcept_NoexceptMove = {
        let __v: Value<p11_move_if_noexcept_NoexceptMove> = Rc::new(RefCell::new(
            <p11_move_if_noexcept_NoexceptMove>::zero_init(),
        ));
        p11_move_if_noexcept_NoexceptMoveImpl::move_from(&__v.as_pointer(), {
            moved_from.as_pointer()
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!(({ (moved.value == 1) && ({ (*moved_from.borrow()).value } == 0) }));
    let copied_from: Value<p11_move_if_noexcept_ThrowingMove> = Rc::new(RefCell::new({
        let __v: Value<p11_move_if_noexcept_ThrowingMove> = Rc::new(RefCell::new(
            <p11_move_if_noexcept_ThrowingMove>::zero_init(),
        ));
        p11_move_if_noexcept_ThrowingMoveImpl::new(&__v.as_pointer(), { 2 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut copied: p11_move_if_noexcept_ThrowingMove = {
        let __v: Value<p11_move_if_noexcept_ThrowingMove> = Rc::new(RefCell::new(
            <p11_move_if_noexcept_ThrowingMove>::zero_init(),
        ));
        p11_move_if_noexcept_ThrowingMoveImpl::copy_from(&__v.as_pointer(), {
            copied_from.as_pointer()
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!(({ (copied.value == 2) && ({ (*copied_from.borrow()).value } == 2) }));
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
pub trait p10_forward_in_template_AImpl {
    fn new(&self, value: i32);
    fn copy_from(&self, other: Ptr<p10_forward_in_template_A>);
    fn move_from(&self, other: Ptr<p10_forward_in_template_A>);
}
impl p10_forward_in_template_AImpl for Ptr<p10_forward_in_template_A> {
    fn new(&self, mut value: i32) {
        {
            let __f = value;
            self.with_mut(|__s| __s.value = __f);
        }
        {
            let __f = 0;
            self.with_mut(|__s| __s.copies = __f);
        }
        {
            let __f = 0;
            self.with_mut(|__s| __s.moves = __f);
        }
    }
    fn copy_from(&self, other: Ptr<p10_forward_in_template_A>) {
        {
            let __f = other.with(|__s| __s.value);
            self.with_mut(|__s| __s.value = __f);
        }
        {
            let __f = (other.with(|__s| __s.copies) + 1);
            self.with_mut(|__s| __s.copies = __f);
        }
        {
            let __f = 0;
            self.with_mut(|__s| __s.moves = __f);
        }
    }
    fn move_from(&self, other: Ptr<p10_forward_in_template_A>) {
        {
            let __f = other.with(|__s| __s.value);
            self.with_mut(|__s| __s.value = __f);
        }
        {
            let __f = 0;
            self.with_mut(|__s| __s.copies = __f);
        }
        {
            let __f = (other.with(|__s| __s.moves) + 1);
            self.with_mut(|__s| __s.moves = __f);
        }
        field!(other, value).write(0);
    }
}
pub trait p11_move_if_noexcept_NoexceptMoveImpl {
    fn new(&self, value: i32);
    fn copy_from(&self, other: Ptr<p11_move_if_noexcept_NoexceptMove>);
    fn move_from(&self, other: Ptr<p11_move_if_noexcept_NoexceptMove>);
}
impl p11_move_if_noexcept_NoexceptMoveImpl for Ptr<p11_move_if_noexcept_NoexceptMove> {
    fn new(&self, mut value: i32) {
        {
            let __f = value;
            self.with_mut(|__s| __s.value = __f);
        }
    }
    fn copy_from(&self, other: Ptr<p11_move_if_noexcept_NoexceptMove>) {
        {
            let __f = other.with(|__s| __s.value);
            self.with_mut(|__s| __s.value = __f);
        }
    }
    fn move_from(&self, other: Ptr<p11_move_if_noexcept_NoexceptMove>) {
        {
            let __f = other.with(|__s| __s.value);
            self.with_mut(|__s| __s.value = __f);
        }
        field!(other, value).write(0);
    }
}
pub trait p11_move_if_noexcept_ThrowingMoveImpl {
    fn new(&self, value: i32);
    fn copy_from(&self, other: Ptr<p11_move_if_noexcept_ThrowingMove>);
    fn move_from(&self, other: Ptr<p11_move_if_noexcept_ThrowingMove>);
}
impl p11_move_if_noexcept_ThrowingMoveImpl for Ptr<p11_move_if_noexcept_ThrowingMove> {
    fn new(&self, mut value: i32) {
        {
            let __f = value;
            self.with_mut(|__s| __s.value = __f);
        }
    }
    fn copy_from(&self, other: Ptr<p11_move_if_noexcept_ThrowingMove>) {
        {
            let __f = other.with(|__s| __s.value);
            self.with_mut(|__s| __s.value = __f);
        }
    }
    fn move_from(&self, other: Ptr<p11_move_if_noexcept_ThrowingMove>) {
        {
            let __f = other.with(|__s| __s.value);
            self.with_mut(|__s| __s.value = __f);
        }
        field!(other, value).write(0);
    }
}
pub trait p6_forward_like_HolderImpl {
    fn move_from(&self, _a0: Ptr<p6_forward_like_Holder>);
}
impl p6_forward_like_HolderImpl for Ptr<p6_forward_like_Holder> {
    fn move_from(&self, _a0: Ptr<p6_forward_like_Holder>) {
        {
            let __f = {
                let __v: Value<p6_forward_like_Movable> =
                    Rc::new(RefCell::new(<p6_forward_like_Movable>::zero_init()));
                p6_forward_like_MovableImpl::move_from(&__v.as_pointer(), {
                    field_ptr!(_a0, member)
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.member = __f);
        }
    }
}
pub trait p6_forward_like_MovableImpl {
    fn new(&self, value: i32);
    fn copy_from(&self, other: Ptr<p6_forward_like_Movable>);
    fn move_from(&self, other: Ptr<p6_forward_like_Movable>);
}
impl p6_forward_like_MovableImpl for Ptr<p6_forward_like_Movable> {
    fn new(&self, mut value: i32) {
        {
            let __f = value;
            self.with_mut(|__s| __s.value = __f);
        }
    }
    fn copy_from(&self, other: Ptr<p6_forward_like_Movable>) {
        {
            let __f = other.with(|__s| __s.value);
            self.with_mut(|__s| __s.value = __f);
        }
    }
    fn move_from(&self, other: Ptr<p6_forward_like_Movable>) {
        {
            let __f = other.with(|__s| __s.value);
            self.with_mut(|__s| __s.value = __f);
        }
        field!(other, value).write(0);
    }
}
pub trait p9_move_MovableImpl {
    fn new(&self, value: i32);
    fn move_from(&self, other: Ptr<p9_move_Movable>);
}
impl p9_move_MovableImpl for Ptr<p9_move_Movable> {
    fn new(&self, mut value: i32) {
        {
            let __f = value;
            self.with_mut(|__s| __s.value = __f);
        }
    }
    fn move_from(&self, other: Ptr<p9_move_Movable>) {
        {
            let __f = other.with(|__s| __s.value);
            self.with_mut(|__s| __s.value = __f);
        }
        field!(other, value).write(0);
    }
}
pub fn __cpp2rust_init_globals() {}
