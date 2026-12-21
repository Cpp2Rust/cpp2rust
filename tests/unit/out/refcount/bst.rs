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
pub struct node_t {
    #[offset(0)]
    #[byte_size(8)]
    pub left: Ptr<node_t>,
    #[offset(8)]
    #[byte_size(8)]
    pub right: Ptr<node_t>,
    #[offset(16)]
    pub value: i32,
}
pub fn find_0(mut node: Ptr<node_t>, mut value: i32) -> Ptr<node_t> {
    if ({ value } < { node.with(|__s| __s.value) })
        && (!((node.with(|__s| __s.left.clone())).is_null()))
    {
        return ({ find_0(node.with(|__s| __s.left.clone()), value) });
    } else if ({ value } > { node.with(|__s| __s.value) })
        && (!((node.with(|__s| __s.right.clone())).is_null()))
    {
        return ({ find_0(node.with(|__s| __s.right.clone()), value) });
    } else if ({ value } == { node.with(|__s| __s.value) }) {
        return node;
    }
    return Ptr::<node_t>::null();
}
pub fn insert_1(mut node: Ptr<node_t>, mut new_node: Ptr<node_t>) -> Ptr<node_t> {
    if (node).is_null() {
        return new_node;
    }
    if ({ new_node.with(|__s| __s.value) } < { node.with(|__s| __s.value) }) {
        let __rhs = ({ insert_1(node.with(|__s| __s.left.clone()), (new_node).clone()) });
        field!(node, left).write(__rhs);
    } else if ({ new_node.with(|__s| __s.value) } > { node.with(|__s| __s.value) }) {
        let __rhs = ({ insert_1(node.with(|__s| __s.right.clone()), (new_node).clone()) });
        field!(node, right).write(__rhs);
    }
    return node;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let tree: Value<Option<Value<node_t>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<node_t > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<node_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <node_t as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<node_t>>::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new(node_t {
                        left: Ptr::<node_t>::null(),
                        right: Ptr::<node_t>::null(),
                        value: 0,
                    }))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_tree = std::mem::DropGuard::new(tree.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let n1: Value<Option<Value<node_t>>> = Rc::new(RefCell::new({
        temporary!(__tmp_1: Value<node_t > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<node_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <node_t as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<node_t>>::bind(temporary!(
                    __tmp_1 = Rc::new(RefCell::new(node_t {
                        left: Ptr::<node_t>::null(),
                        right: Ptr::<node_t>::null(),
                        value: 1,
                    }))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_n1 = std::mem::DropGuard::new(n1.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let n2: Value<Option<Value<node_t>>> = Rc::new(RefCell::new({
        temporary!(__tmp_2: Value<node_t > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<node_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <node_t as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<node_t>>::bind(temporary!(
                    __tmp_2 = Rc::new(RefCell::new(node_t {
                        left: Ptr::<node_t>::null(),
                        right: Ptr::<node_t>::null(),
                        value: 2,
                    }))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_n2 = std::mem::DropGuard::new(n2.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let n3: Value<Option<Value<node_t>>> = Rc::new(RefCell::new({
        temporary!(__tmp_3: Value<node_t > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<node_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <node_t as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<node_t>>::bind(temporary!(
                    __tmp_3 = Rc::new(RefCell::new(node_t {
                        left: Ptr::<node_t>::null(),
                        right: Ptr::<node_t>::null(),
                        value: 3,
                    }))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_n3 = std::mem::DropGuard::new(n3.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let n4: Value<Option<Value<node_t>>> = Rc::new(RefCell::new({
        temporary!(__tmp_4: Value<node_t > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __value: Value<node_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            <node_t as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                __value.as_pointer(),
                (<RvalueRef<node_t>>::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new(node_t {
                        left: Ptr::<node_t>::null(),
                        right: Ptr::<node_t>::null(),
                        value: 4,
                    }))
                )),),
            );
            Some(__value)
        }
    }));
    let _dtor_n4 = std::mem::DropGuard::new(n4.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let mut ptr1: Ptr<node_t> = ({ (*tree.borrow()).as_pointer() });
    ptr1 = ({ insert_1((ptr1).clone(), ({ (*n1.borrow()).as_pointer() })) });
    ptr1 = ({ insert_1((ptr1).clone(), ({ (*n2.borrow()).as_pointer() })) });
    ptr1 = ({ insert_1((ptr1).clone(), ({ (*n3.borrow()).as_pointer() })) });
    ptr1 = ({ insert_1((ptr1).clone(), ({ (*n4.borrow()).as_pointer() })) });
    assert!(
        ((((((({ find_0((ptr1).clone(), 0,) }).with(|__s| __s.value) == 0)
            && (({ find_0((ptr1).clone(), 1,) }).with(|__s| __s.value) == 1))
            && (({ find_0((ptr1).clone(), 2,) }).with(|__s| __s.value) == 2))
            && (({ find_0((ptr1).clone(), 3,) }).with(|__s| __s.value) == 3))
            && (({ find_0((ptr1).clone(), 4,) }).with(|__s| __s.value) == 4))
            && (({ find_0((ptr1).clone(), 5,) }).is_null()))
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for node_t {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            (__p.clone()).write(args.read());
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
