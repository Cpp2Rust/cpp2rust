extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(16)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(8)]
    pub x1: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub x2: Ptr<i32>,
}
pub fn mkPair_0(x1: Ptr<i32>, x2: Ptr<i32>) -> Pair {
    return Pair {
        x1: (x1).clone(),
        x2: (x2).clone(),
    };
}
pub fn fill_1(arr: Ptr<Option<Value<Box<[Ptr<i32>]>>>>, n1: Ptr<i32>) {
    let n2: Value<i32> = Rc::new(RefCell::new((n1.read())));
    let pair: Value<Pair> = Rc::new(RefCell::new(({ mkPair_0((n1).clone(), n2.as_pointer()) })));
    ({ (*arr.upgrade().deref()).decay().offset(0_usize) })
        .write(({ (*pair.borrow()).x1.clone() }).clone());
    ({ (*arr.upgrade().deref()).decay().offset(1_usize) })
        .write(({ (*pair.borrow()).x2.clone() }).clone());
}
pub fn any_2(arr: Ptr<Option<Value<Box<[Ptr<i32>]>>>>, n1: Ptr<i32>) -> bool {
    let mut out: bool = false;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ({ (*i.borrow()) } < { (n1.read()) }) {
            'for_body: {
                out = (out)
                    || (((({
                        (*arr.upgrade().deref())
                            .decay()
                            .offset(({ ((*i.borrow()) as usize) }))
                    })
                    .read())
                    .read())
                        == 0);
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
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
    ({ fill_1(arr.as_pointer(), n.as_pointer()) });
    return (({ any_2(arr.as_pointer(), n.as_pointer()) }) as i32);
}
pub fn __cpp2rust_init_globals() {}
