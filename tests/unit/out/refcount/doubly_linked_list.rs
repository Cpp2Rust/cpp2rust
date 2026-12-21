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
#[byte_size(24)]
pub struct Node {
    #[offset(0)]
    pub val: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node>,
    #[offset(16)]
    #[byte_size(8)]
    pub prev: Ptr<Node>,
}
impl Node {
    pub fn SetNext(self: LvalueRef<Self>, mut n: Ptr<Node>) {
        let this = self.as_pointer();
        field!(this, next).write((n).clone());
    }
    pub fn SetPrev(self: LvalueRef<Self>, mut p: Ptr<Node>) {
        let this = self.as_pointer();
        field!(this, prev).write((p).clone());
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
pub fn FindBack_1(mut tail: Ptr<Node>, mut idx: i32) -> Ptr<Node> {
    let mut curr: Ptr<Node> = (tail).clone();
    {
        let mut i: i32 = 0;
        'loop_: while (i < idx) {
            'for_body: {
                curr = curr.with(|__s| __s.prev.clone());
            }
            i.postfix_inc();
        }
    }
    return curr;
}
pub fn Append_2(head: LvalueRef<Node>, new_node: LvalueRef<Node>) {
    let head = head.as_pointer();
    let new_node = new_node.as_pointer();
    let mut curr: Ptr<Node> = (head).clone();
    'loop_: while !((curr.with(|__s| __s.next.clone())).is_null()) {
        curr = curr.with(|__s| __s.next.clone());
    }
    ({ (curr).clone().bind_lvalue().SetNext((new_node).clone()) });
    ({ (new_node).clone().bind_lvalue().SetPrev((curr).clone()) });
}
pub fn Delete_3(mut head: Ptr<Node>, mut val: i32) -> Ptr<Node> {
    let mut curr: Ptr<Node> = (head).clone();
    'loop_: while !((curr).is_null()) {
        if ({ curr.with(|__s| __s.val) } == { val }) {
            let mut prev: Ptr<Node> = curr.with(|__s| __s.prev.clone());
            let mut next: Ptr<Node> = curr.with(|__s| __s.next.clone());
            if !((prev).is_null()) {
                field!(prev, next).write((next).clone());
            }
            if !((next).is_null()) {
                field!(next, prev).write((prev).clone());
            }
            if !((prev).is_null()) {
                return head;
            } else {
                return next;
            }
        }
        curr = curr.with(|__s| __s.next.clone());
    }
    return head;
}
pub fn Tail_4(mut head: Ptr<Node>) -> Ptr<Node> {
    let mut curr: Ptr<Node> = (head).clone();
    'loop_: while !((curr.with(|__s| __s.next.clone())).is_null()) {
        curr = curr.with(|__s| __s.next.clone());
    }
    return curr;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n0: Value<Node> = Rc::new(RefCell::new(Node {
        val: 5,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let mut head: Ptr<Node> = (n0.as_pointer());
    let n1: Value<Node> = Rc::new(RefCell::new(Node {
        val: 4,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n2: Value<Node> = Rc::new(RefCell::new(Node {
        val: 3,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n3: Value<Node> = Rc::new(RefCell::new(Node {
        val: 2,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n4: Value<Node> = Rc::new(RefCell::new(Node {
        val: 1,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n5: Value<Node> = Rc::new(RefCell::new(Node {
        val: 0,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n6: Value<Node> = Rc::new(RefCell::new(Node {
        val: -1_i32,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    let n7: Value<Node> = Rc::new(RefCell::new(Node {
        val: -2_i32,
        next: Ptr::<Node>::null(),
        prev: Ptr::<Node>::null(),
    }));
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n1.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n2.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n3.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n4.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n5.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n6.as_pointer()),
        )
    });
    ({
        Append_2(
            LvalueRef::bind((head).clone()),
            LvalueRef::bind(n7.as_pointer()),
        )
    });
    head = ({ Delete_3((head).clone(), 5) });
    head = ({ Delete_3((head).clone(), 0) });
    head = ({ Delete_3((head).clone(), -2_i32) });
    let mut tail: Ptr<Node> = ({ Tail_4((head).clone()) });
    assert!((({ Find_0((head).clone(), 0,) }).with(|__s| __s.val) == 4));
    assert!((({ Find_0((head).clone(), 1,) }).with(|__s| __s.val) == 3));
    assert!((({ Find_0((head).clone(), 2,) }).with(|__s| __s.val) == 2));
    assert!((({ Find_0((head).clone(), 3,) }).with(|__s| __s.val) == 1));
    assert!((({ Find_0((head).clone(), 4,) }).with(|__s| __s.val) == -1_i32));
    assert!((({ Find_0((head).clone(), 5,) }).is_null()));
    assert!((({ FindBack_1((tail).clone(), 0,) }).with(|__s| __s.val) == -1_i32));
    assert!((({ FindBack_1((tail).clone(), 1,) }).with(|__s| __s.val) == 1));
    assert!((({ FindBack_1((tail).clone(), 2,) }).with(|__s| __s.val) == 2));
    assert!((({ FindBack_1((tail).clone(), 3,) }).with(|__s| __s.val) == 3));
    assert!((({ FindBack_1((tail).clone(), 4,) }).with(|__s| __s.val) == 4));
    assert!(((({ FindBack_1((tail).clone(), 4,) }).with(|__s| __s.prev.clone())).is_null()));
    assert!(
        (({ Find_0((head).clone(), 0,) })
            .with(|__s| __s.next.clone())
            .with(|__s| __s.val)
            == 3)
    );
    assert!(
        (({ Find_0((head).clone(), 1,) })
            .with(|__s| __s.next.clone())
            .with(|__s| __s.next.clone())
            .with(|__s| __s.val)
            == 1)
    );
    assert!(
        (({ Find_0((head).clone(), 2,) })
            .with(|__s| __s.prev.clone())
            .with(|__s| __s.val)
            == 3)
    );
    assert!(((({ Find_0((head).clone(), 4,) }).with(|__s| __s.next.clone())).is_null()));
    assert!(
        (({ FindBack_1((tail).clone(), 1,) })
            .with(|__s| __s.prev.clone())
            .with(|__s| __s.prev.clone())
            .with(|__s| __s.val)
            == 3)
    );
    field!(
        ({ Find_0((head).clone(), 0,) }).with(|__s| __s.next.clone()),
        val
    )
    .write(30);
    assert!((({ Find_0((head).clone(), 1,) }).with(|__s| __s.val) == 30));
    let __rhs = (({ Find_0((head).clone(), 0) }).with(|__s| __s.val)
        + ({ Find_0((head).clone(), 3) }).with(|__s| __s.val));
    field!(
        ({ Find_0((head).clone(), 1,) }).with(|__s| __s.next.clone()),
        val
    )
    .write(__rhs);
    assert!((({ Find_0((head).clone(), 2,) }).with(|__s| __s.val) == (4 + 1)));
    let mut sum: i32 = ((((({ Find_0((head).clone(), 0) }).with(|__s| __s.val)
        + ({ Find_0((head).clone(), 1) }).with(|__s| __s.val))
        + ({ Find_0((head).clone(), 2) }).with(|__s| __s.val))
        + ({ Find_0((head).clone(), 3) }).with(|__s| __s.val))
        + ({ Find_0((head).clone(), 4) }).with(|__s| __s.val));
    assert!((sum == ((((4 + 30) + 5) + 1) + -1_i32)));
    assert!(
        (({ ({ Find_0((head).clone(), 0,) }).with(|__s| __s.val) } + {
            ({ FindBack_1((tail).clone(), 0) }).with(|__s| __s.val)
        }) == (4 + -1_i32))
    );
    assert!(
        ({
            ({ Find_0((head).clone(), 2) })
                .with(|__s| __s.next.clone())
                .with(|__s| __s.val)
        } == { ({ FindBack_1((tail).clone(), 1,) }).with(|__s| __s.val) })
    );
    assert!(
        ({ ({ Find_0((head).clone(), 0,) }).with(|__s| __s.prev.clone()) } == {
            ({ FindBack_1((tail).clone(), 4) }).with(|__s| __s.prev.clone())
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
