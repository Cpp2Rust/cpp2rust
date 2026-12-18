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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(8)]
    pub x1: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub x2: Ptr<i32>,
}
pub fn mkPair_0(x1: LvalueRef<i32>, x2: LvalueRef<i32>) -> Pair {
    let x1 = x1.as_pointer();
    let x2 = x2.as_pointer();
    return Pair {
        x1: (x1).clone(),
        x2: (x2).clone(),
    };
}
pub fn fill_1(arr: LvalueRef<Option<Value<Box<[Ptr<i32>]>>>>, n1: LvalueRef<i32>) {
    let arr = arr.as_pointer();
    let n1 = n1.as_pointer();
    let n2: Value<i32> = Rc::new(RefCell::new((n1.read())));
    let pair: Value<Pair> = Rc::new(RefCell::new(
        ({
            mkPair_0(
                LvalueRef::bind((n1).clone()),
                LvalueRef::bind(n2.as_pointer()),
            )
        }),
    ));
    ({
        (*arr.upgrade().deref())
            .decay()
            .offset((0_usize))
            .bind_lvalue()
    })
    .as_pointer()
    .write(({ (*pair.borrow()).x1.clone() }).clone());
    ({
        (*arr.upgrade().deref())
            .decay()
            .offset((1_usize))
            .bind_lvalue()
    })
    .as_pointer()
    .write(({ (*pair.borrow()).x2.clone() }).clone());
}
pub fn any_2(arr: LvalueRef<Option<Value<Box<[Ptr<i32>]>>>>, n1: LvalueRef<i32>) -> bool {
    let arr = arr.as_pointer();
    let n1 = n1.as_pointer();
    let mut out: bool = false;
    {
        let mut i: i32 = 0;
        'loop_: while ({ i } < { (n1.read()) }) {
            'for_body: {
                out = (out)
                    || (((({
                        (*arr.upgrade().deref())
                            .decay()
                            .offset((i as usize))
                            .bind_lvalue()
                    })
                    .as_pointer()
                    .read())
                    .read())
                        == 0);
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<i32> = Rc::new(RefCell::new(2));
    let arr: Value<Option<Value<Box<[Ptr<i32>]>>>> =
        Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
            (0..({ ((*n.borrow()) as usize) }))
                .map(|_| Ptr::<i32>::null())
                .collect::<Box<[_]>>(),
        )))));
    let _dtor_arr = std::mem::DropGuard::new(arr.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({
        fill_1(
            LvalueRef::bind(arr.as_pointer()),
            LvalueRef::bind(n.as_pointer()),
        )
    });
    return (({
        any_2(
            LvalueRef::bind(arr.as_pointer()),
            LvalueRef::bind(n.as_pointer()),
        )
    }) as i32);
}
pub fn __cpp2rust_init_globals() {}
