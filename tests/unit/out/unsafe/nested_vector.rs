#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Node {
    pub value: i32,
    pub children: CxxVector<Node>,
}
impl Node {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Node>) {
        let _a0 = (_a0.as_ptr() as *mut Node);
        (&raw mut (*this).value).write((*_a0).value);
        Constructor::construct(
            (&raw mut (*this).children),
            ((&mut (*_a0).children).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(0);
        Constructor::construct((&raw mut (*this).children), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Even {
    pub next: CxxVector<Odd>,
}
impl Even {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Even>>) {
        let _a0 = (_a0.as_ptr() as *const Even);
        Constructor::construct(
            (&raw mut (*this).next),
            ((&(*_a0).next).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Even>) {
        let _a0 = (_a0.as_ptr() as *mut Even);
        Constructor::construct((&raw mut (*this).next), ((&mut (*_a0).next).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).next), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Odd {
    pub copies: i32,
    pub next: CxxVector<Even>,
}
impl Odd {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).copies).write(0);
        Constructor::construct((&raw mut (*this).next), ());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Odd>>) {
        let o = (o.as_ptr() as *const Odd);
        (&raw mut (*this).copies).write((((*o).copies) + (1)));
        Constructor::construct((&raw mut (*this).next), ((&(*o).next).bind_lvalue_const(),));
    }
}
pub unsafe fn sum_0(node: LvalueRef<Const<Node>>) -> i32 {
    let node = (node.as_ptr() as *const Node);
    let mut result: i32 = (*node).value;
    {
        let mut __begin1: RandomAccessIterator<Node> = ((*node).children).begin();
        let mut __end1: RandomAccessIterator<Node> = ((*node).children).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let child: *const Node =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *const Node));
            result += sum_0(LvalueRef::bind(child));
        }
    }
    return result;
}
pub unsafe fn recursive_types_1() {
    object!(child, Node::constructor_1());
    child.value = 2;
    {
        temporary!(__tmp_0: Node = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut child.children).bind_lvalue(),
            (temporary!(__tmp_0, Node::constructor_1(&raw mut __tmp_0))).bind_rvalue(),
        )
    };
    (*(child.children).element((0_usize))).value = 5;
    object!(root, Node::constructor_1());
    CxxVector::push_back(
        (&mut root.children).bind_lvalue(),
        (&mut child).bind_lvalue_const(),
    );
    CxxVector::push_back(
        (&mut root.children).bind_lvalue(),
        (&mut child).bind_lvalue_const(),
    );
    let mut copy: Node = root.clone();
    let _dtor_copy = DestroyGuard::new(&raw mut copy);
    (*((*(copy.children).element((1_usize))).children).element((0_usize))).value = 10;
    assert!(
        (((sum_0(LvalueRef::bind(&root),)) == (14)) && ((sum_0(LvalueRef::bind(&copy),)) == (19)))
    );
    object!(even, Even::constructor_1());
    {
        temporary!(__tmp_1: Odd = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut even.next).bind_lvalue(),
            (temporary!(__tmp_1, Odd::constructor_1(&raw mut __tmp_1))).bind_rvalue(),
        )
    };
    assert!((((*(even.next).element((0_usize))).copies) == (1)));
    object!(other, Even::constructor_2(LvalueRef::bind(&even)));
    assert!(
        ((((*(other.next).element((0_usize))).copies) == (2))
            && (((*(even.next).element((0_usize))).copies) == (1)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        v1,
        (CxxVector<CxxVector<i32>>),
        |v1| Constructor::construct((v1), ())
    );
    object!(v2, (CxxVector<i32>), |v2| Constructor::construct(
        (v2),
        (
            (&mut (CxxInitializerList::new((&mut ([1,]) as *const i32), 1)))
                .bind_parameter_object(),
        )
    ));
    CxxVector::push_back((&mut v1).bind_lvalue(), (&mut v2).bind_lvalue_const());
    assert!(((*(*(v1).back()).at((0_usize))) == (1)));
    recursive_types_1();
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Node {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Odd {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Odd::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Even {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        Even::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Node {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Node::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Odd {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Odd::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Even {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        Even::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
