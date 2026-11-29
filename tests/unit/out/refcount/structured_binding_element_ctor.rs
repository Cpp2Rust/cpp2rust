extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct Elem {
    #[offset(0)]
    pub v: i32,
}
impl Clone for Elem {
    fn clone(&self) -> Self {
        let __src: Value<Elem> = Rc::new(RefCell::new(Elem { v: self.v.clone() }));
        let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
        ElemImpl::copy_from(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, Default)]
#[byte_size(8)]
pub struct Two {
    #[offset(0)]
    #[byte_size(4)]
    pub a: Elem,
    #[offset(4)]
    #[byte_size(4)]
    pub b: Elem,
}
pub fn make_two_2() -> Two {
    return Two {
        a: {
            let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            ElemImpl::new(&__v.as_pointer(), { 1 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        b: {
            let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            ElemImpl::new(&__v.as_pointer(), { 2 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<Two> = Rc::new(RefCell::new(Two {
        a: {
            let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            ElemImpl::new(&__v.as_pointer(), { 1 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        b: {
            let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            ElemImpl::new(&__v.as_pointer(), { 2 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    }));
    let mut base_copies: i32 = copies_0.with(|rc| *rc.borrow());
    let mut base_moves: i32 = moves_1.with(|rc| *rc.borrow());
    let __decomp_3: Value<Two> = Rc::new(RefCell::new((*t.borrow()).clone()));
    assert!((copies_0.with(|rc| *rc.borrow()) == (base_copies + 2)));
    assert!((moves_1.with(|rc| *rc.borrow()) == base_moves));
    assert!(({ ({ (*__decomp_3.borrow()).a.v } == 101) }));
    assert!(({ ({ (*__decomp_3.borrow()).b.v } == 102) }));
    let __decomp_4: Ptr<Two> = t.as_pointer();
    assert!((copies_0.with(|rc| *rc.borrow()) == (base_copies + 2)));
    assert!(({ ({ (*__decomp_4.upgrade().deref()).a.v } == 1) }));
    field!(field!(__decomp_4, a), v).write(50);
    assert!(({ ({ (*t.borrow()).a.v } == 50) }));
    let __decomp_5: Value<Two> = Rc::new(RefCell::new({
        let __v: Value<Two> = Rc::new(RefCell::new(<Two>::zero_init()));
        TwoImpl::move_from(&__v.as_pointer(), { t.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!((moves_1.with(|rc| *rc.borrow()) == (base_moves + 2)));
    assert!(({ ({ (*__decomp_5.borrow()).a.v } == 1050) }));
    assert!(({ ({ (*__decomp_5.borrow()).b.v } == 1002) }));
    assert!(({ ({ (*t.borrow()).a.v } == -1_i32) }));
    let mut before_copies: i32 = copies_0.with(|rc| *rc.borrow());
    let mut before_moves: i32 = moves_1.with(|rc| *rc.borrow());
    let __decomp_6: Value<Two> = Rc::new(RefCell::new(({ make_two_2() })));
    assert!((copies_0.with(|rc| *rc.borrow()) == before_copies));
    assert!((moves_1.with(|rc| *rc.borrow()) == before_moves));
    assert!(({ ({ (*__decomp_6.borrow()).a.v } == 1) }));
    let p: Value<(Value<Elem>, Value<Elem>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new({
            let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            ElemImpl::new(&__v.as_pointer(), { 7 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
        Rc::new(RefCell::new({
            let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
            ElemImpl::new(&__v.as_pointer(), { 8 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })),
    )));
    before_copies = copies_0.with(|rc| *rc.borrow());
    let __decomp_7: Value<(Value<Elem>, Value<Elem>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((*p.borrow()).0.borrow().clone())),
        Rc::new(RefCell::new((*p.borrow()).1.borrow().clone())),
    )));
    let x: Ptr<Elem> = ({ (*__decomp_7.borrow()).get_value::<0>().as_pointer() });
    let y: Ptr<Elem> = ({ (*__decomp_7.borrow()).get_value::<1>().as_pointer() });
    assert!((copies_0.with(|rc| *rc.borrow()) == (before_copies + 2)));
    assert!(({ ({ (*x.upgrade().deref()).v } == ({ (*(*p.borrow()).0.borrow()).v } + 100)) }));
    assert!(({ ({ (*y.upgrade().deref()).v } == ({ (*(*p.borrow()).1.borrow()).v } + 100)) }));
    return 0;
}
pub trait ElemImpl {
    fn new(&self, v: i32);
    fn copy_from(&self, other: Ptr<Elem>);
    fn move_from(&self, other: Ptr<Elem>);
}
impl ElemImpl for Ptr<Elem> {
    fn new(&self, mut v: i32) {
        {
            let __f = v;
            self.with_mut(|__s| __s.v = __f);
        }
    }
    fn copy_from(&self, other: Ptr<Elem>) {
        {
            let __f = (other.with(|__s| __s.v) + 100);
            self.with_mut(|__s| __s.v = __f);
        }
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    fn move_from(&self, other: Ptr<Elem>) {
        {
            let __f = (other.with(|__s| __s.v) + 1000);
            self.with_mut(|__s| __s.v = __f);
        }
        field!(other, v).write(-1_i32);
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub trait TwoImpl {
    fn move_from(&self, _a0: Ptr<Two>);
}
impl TwoImpl for Ptr<Two> {
    fn move_from(&self, _a0: Ptr<Two>) {
        {
            let __f = {
                let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
                ElemImpl::move_from(&__v.as_pointer(), { field_ptr!(_a0, a) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.a = __f);
        }
        {
            let __f = {
                let __v: Value<Elem> = Rc::new(RefCell::new(<Elem>::zero_init()));
                ElemImpl::move_from(&__v.as_pointer(), { field_ptr!(_a0, b) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.b = __f);
        }
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
