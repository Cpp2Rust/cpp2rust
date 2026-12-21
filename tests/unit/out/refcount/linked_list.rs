#![feature(arbitrary_self_types)]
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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Node {
    #[offset(0)]
    pub val: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node>,
}
impl Node {
    pub fn SetNext(self: LvalueRef<Self>, mut next: Ptr<Node>) {
        let this = self.as_pointer();
        field!(this, next).write((next).clone());
    }
}
pub fn Find_0(mut head: Ptr<Node>, mut idx: i32) -> Ptr<Node> {
    let mut curr: Ptr<Node> = (head).clone();
    {
        let mut i: i32 = 0;
        'loop_: while (i < idx) {
            'for_body: {
                curr = curr.with(|__s| __s.next.clone());
            }
            i.postfix_inc();
        }
    }
    return curr;
}
pub fn Append_1(head: LvalueRef<Node>, new_node: LvalueRef<Node>) {
    let head = head.as_pointer();
    let new_node = new_node.as_pointer();
    let mut curr: Ptr<Node> = (head).clone();
    'loop_: while !((curr.with(|__s| __s.next.clone())).is_null()) {
        curr = curr.with(|__s| __s.next.clone());
    }
    ({ (curr).clone().bind_lvalue().SetNext((new_node).clone()) });
}
pub fn Delete_2(mut head: Ptr<Node>, mut val: i32) -> Ptr<Node> {
    let mut curr: Ptr<Node> = (head).clone();
    let mut prev: Ptr<Node> = Ptr::<Node>::null();
    'loop_: while !((curr).is_null()) {
        if ({ curr.with(|__s| __s.val) } == { val }) {
            if !((prev).is_null()) {
                field!(prev, next).write(curr.with(|__s| __s.next.clone()));
                return head;
            } else {
                return curr.with(|__s| __s.next.clone());
            }
        }
        prev = (curr).clone();
        curr = curr.with(|__s| __s.next.clone());
    }
    return head;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n0: Value<Node> = Rc::new(RefCell::new(Node {
        val: 5,
        next: Ptr::<Node>::null(),
    }));
    let mut head: Ptr<Node> = (n0.as_pointer());
    let n1: Value<Node> = Rc::new(RefCell::new(Node {
        val: 4,
        next: Ptr::<Node>::null(),
    }));
    let n2: Value<Node> = Rc::new(RefCell::new(Node {
        val: 3,
        next: Ptr::<Node>::null(),
    }));
    let n3: Value<Node> = Rc::new(RefCell::new(Node {
        val: 2,
        next: Ptr::<Node>::null(),
    }));
    let n4: Value<Node> = Rc::new(RefCell::new(Node {
        val: 1,
        next: Ptr::<Node>::null(),
    }));
    let n5: Value<Node> = Rc::new(RefCell::new(Node {
        val: 0,
        next: Ptr::<Node>::null(),
    }));
    let n6: Value<Node> = Rc::new(RefCell::new(Node {
        val: -1_i32,
        next: Ptr::<Node>::null(),
    }));
    let n7: Value<Node> = Rc::new(RefCell::new(Node {
        val: -2_i32,
        next: Ptr::<Node>::null(),
    }));
    ({
        Append_1(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n1.as_pointer()),
        )
    });
    ({
        Append_1(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n2.as_pointer()),
        )
    });
    ({
        Append_1(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n3.as_pointer()),
        )
    });
    ({
        Append_1(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n4.as_pointer()),
        )
    });
    ({
        Append_1(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n5.as_pointer()),
        )
    });
    ({
        Append_1(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n6.as_pointer()),
        )
    });
    ({
        Append_1(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n7.as_pointer()),
        )
    });
    head = ({ Delete_2((head).clone(), 5) });
    head = ({ Delete_2((head).clone(), 0) });
    head = ({ Delete_2((head).clone(), -2_i32) });
    assert!(
        ((((((({ Find_0((head).clone(), 0,) }).with(|__s| __s.val) == 4)
            && (({ Find_0((head).clone(), 1,) }).with(|__s| __s.val) == 3))
            && (({ Find_0((head).clone(), 2,) }).with(|__s| __s.val) == 2))
            && (({ Find_0((head).clone(), 3,) }).with(|__s| __s.val) == 1))
            && (({ Find_0((head).clone(), 4,) }).with(|__s| __s.val) == -1_i32))
            && (({ Find_0((head).clone(), 5,) }).is_null()))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
