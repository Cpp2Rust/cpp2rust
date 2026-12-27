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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Node {
    #[offset(0)]
    pub value: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub children: CxxVector<Node>,
}
impl Node {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Node>) {
        let _a0 = _a0.as_pointer();
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
        CxxVector::construct(
            (field_ptr!(this, children)),
            ((field_ptr!(_a0, children)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(0);
        CxxVector::construct((field_ptr!(this, children)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Even {
    #[offset(0)]
    #[byte_size(24)]
    pub next: CxxVector<Odd>,
}
impl Even {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Even>>) {
        let _a0 = _a0.const_cast();
        CxxVector::construct(
            (field_ptr!(this, next)),
            ((field_ptr!(_a0, next)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Even>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            (field_ptr!(this, next)),
            ((field_ptr!(_a0, next)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct((field_ptr!(this, next)), ());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct Odd {
    #[offset(0)]
    pub copies: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub next: CxxVector<Even>,
}
impl Odd {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, copies).write(0);
        CxxVector::construct((field_ptr!(this, next)), ());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Odd>>) {
        let o = o.const_cast();
        field!(this, copies).write((o.with(|__s| __s.copies) + 1));
        CxxVector::construct(
            (field_ptr!(this, next)),
            ((field_ptr!(o, next)).bind_lvalue_const(),),
        );
    }
}
pub fn sum_0(node: LvalueRef<Const<Node>>) -> i32 {
    let node = node.const_cast();
    let mut result: i32 = node.with(|__s| __s.value);
    {
        let __begin1: Value<RandomAccessIterator<Node>> =
            Rc::new(RefCell::new(((*node.upgrade().deref()).children).begin()));
        let __end1: Value<RandomAccessIterator<Node>> =
            Rc::new(RefCell::new(((*node.upgrade().deref()).children).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let child: Ptr<Node> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            result += ({ sum_0(LvalueRef::bind((child).clone())) });
        }
    }
    return result;
}
pub fn recursive_types_1() {
    object!(child, Node::constructor_1());
    (*child.borrow_mut()).value = 2;
    {
        temporary!(__tmp_0: Value<Node > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (field_ptr!(child.as_pointer(), children)).bind_lvalue(),
            (temporary!(__tmp_0, Node::constructor_1(__tmp_0.as_pointer()))).bind_rvalue(),
        )
    };
    field!(({ ((*child.borrow()).children).element((0_usize)) }), value).write(5);
    object!(root, Node::constructor_1());
    CxxVector::push_back(
        (field_ptr!(root.as_pointer(), children)).bind_lvalue(),
        (child.as_pointer()).bind_lvalue_const(),
    );
    CxxVector::push_back(
        (field_ptr!(root.as_pointer(), children)).bind_lvalue(),
        (child.as_pointer()).bind_lvalue_const(),
    );
    let copy: Value<Node> = Rc::new(RefCell::new((*root.borrow()).clone()));
    let _dtor_copy = DestroyGuard::new(&copy);
    field!(
        ({
            ((*({ ((*copy.borrow()).children).element((1_usize)) })
                .upgrade()
                .deref())
            .children)
                .element((0_usize))
        }),
        value
    )
    .write(10);
    assert!(
        ((({ sum_0(LvalueRef::bind(root.as_pointer()),) }) == 14)
            && (({ sum_0(LvalueRef::bind(copy.as_pointer()),) }) == 19))
    );
    object!(even, Even::constructor_1());
    {
        temporary!(__tmp_1: Value<Odd > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (field_ptr!(even.as_pointer(), next)).bind_lvalue(),
            (temporary!(__tmp_1, Odd::constructor_1(__tmp_1.as_pointer()))).bind_rvalue(),
        )
    };
    assert!((({ ((*even.borrow()).next).element((0_usize)) }).with(|__s| __s.copies) == 1));
    object!(
        other,
        Even::constructor_2(LvalueRef::bind(even.as_pointer()))
    );
    assert!(
        ((({ ((*other.borrow()).next).element((0_usize)) }).with(|__s| __s.copies) == 2)
            && (({ ((*even.borrow()).next).element((0_usize)) }).with(|__s| __s.copies) == 1))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v1, (CxxVector<CxxVector<i32>>), |v1| {
        CxxVector::construct((v1), ())
    });
    object!(v2, (CxxVector<i32>), |v2| CxxVector::construct(
        (v2.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1,])))).decay()),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    CxxVector::push_back((&mut v1), (v2.as_pointer()).bind_lvalue_const());
    assert!(((({ (*(v1).back().upgrade().deref()).at((0_usize)) }).read()) == 1));
    ({ recursive_types_1() });
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Node {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Odd {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Odd::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Even {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Even::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Node {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Node::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Odd {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Odd::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Even {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Even::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {}
