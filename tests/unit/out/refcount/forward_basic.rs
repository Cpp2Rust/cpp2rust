extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type Overload = u32;
pub const Overload_kLvalueOverload: Overload = 1;
pub const Overload_kRvalueOverload: Overload = 2;
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(12)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub copies: i32,
    #[offset(8)]
    pub moves: i32,
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        let __src: Value<Tracked> = Rc::new(RefCell::new(Tracked {
            v: self.v.clone(),
            copies: self.copies.clone(),
            moves: self.moves.clone(),
        }));
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::copy_from(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
pub fn chosen_overload_0(_a0: Ptr<Tracked>) -> Overload {
    return Overload_kLvalueOverload;
}
pub fn chosen_overload_1(_a0: Ptr<Tracked>) -> Overload {
    return Overload_kRvalueOverload;
}
#[derive(
    Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, CppFrom, Default,
)]
#[cpp_from(Tracked, new_1, mut_ptr)]
#[cpp_from_move(Tracked, new_2, ptr)]
#[byte_size(12)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(12)]
    pub t: Tracked,
}
pub fn forward_once_2(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_0((x).clone()) });
}
pub fn forward_once_3(x: Ptr<Tracked>) -> Overload {
    return ({ chosen_overload_1((x).clone()) });
}
pub fn forward_twice_4(x: Ptr<Tracked>) -> Overload {
    return ({ forward_once_2((x).clone()) });
}
pub fn forward_twice_5(x: Ptr<Tracked>) -> Overload {
    return ({ forward_once_3((x).clone()) });
}
pub fn forward_into_ctor_6(x: Ptr<Tracked>) -> Holder {
    return {
        let __v: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
        HolderImpl::new_1(&__v.as_pointer(), { (x).clone() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_into_ctor_7(x: Ptr<Tracked>) -> Holder {
    return {
        let __v: Value<Holder> = Rc::new(RefCell::new(<Holder>::zero_init()));
        HolderImpl::new_2(&__v.as_pointer(), { (x).clone() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let lvalue: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::new(&__v.as_pointer(), { 7 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        ((({ forward_once_2(lvalue.as_pointer(),) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(({ ({ (*lvalue.borrow()).v } == 7) }));
    assert!(
        ((({
            let _x: Value<Tracked> = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::new(&__v.as_pointer(), { 8 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            forward_once_3(_x.as_pointer())
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let relayed: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::new(&__v.as_pointer(), { 9 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        ((({ forward_twice_4(relayed.as_pointer(),) }) as i32)
            == (Overload_kLvalueOverload as i32))
    );
    assert!(({ ({ (*relayed.borrow()).v } == 9) }));
    assert!(
        ((({
            let _x: Value<Tracked> = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::new(&__v.as_pointer(), { 10 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            forward_twice_5(_x.as_pointer())
        }) as i32)
            == (Overload_kRvalueOverload as i32))
    );
    let kept: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::new(&__v.as_pointer(), { 11 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut from_lvalue: Holder = ({ forward_into_ctor_6(kept.as_pointer()) });
    assert!((from_lvalue.t.v == 11));
    assert!((from_lvalue.t.copies == 1));
    assert!((from_lvalue.t.moves == 0));
    assert!(({ ({ (*kept.borrow()).v } == 11) }));
    let mut from_rvalue: Holder = ({
        let _x: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::new(&__v.as_pointer(), { 12 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        forward_into_ctor_7(_x.as_pointer())
    });
    assert!((from_rvalue.t.v == 12));
    assert!((from_rvalue.t.copies == 0));
    assert!((from_rvalue.t.moves == 1));
    return 0;
}
pub trait HolderImpl {
    fn new_1(&self, x: Ptr<Tracked>);
    fn new_2(&self, x: Ptr<Tracked>);
    fn move_from(&self, _a0: Ptr<Holder>);
}
impl HolderImpl for Ptr<Holder> {
    fn new_1(&self, x: Ptr<Tracked>) {
        {
            let __f = {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::copy_from(&__v.as_pointer(), { (x).clone() });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.t = __f);
        }
    }
    fn new_2(&self, x: Ptr<Tracked>) {
        {
            let __f = {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::move_from(&__v.as_pointer(), { (x).clone() });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.t = __f);
        }
    }
    fn move_from(&self, _a0: Ptr<Holder>) {
        {
            let __f = {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::move_from(&__v.as_pointer(), { field_ptr!(_a0, t) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.t = __f);
        }
    }
}
pub trait TrackedImpl {
    fn new(&self, v: i32);
    fn copy_from(&self, o: Ptr<Tracked>);
    fn move_from(&self, o: Ptr<Tracked>);
}
impl TrackedImpl for Ptr<Tracked> {
    fn new(&self, mut v: i32) {
        {
            let __f = v;
            self.with_mut(|__s| __s.v = __f);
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
    fn copy_from(&self, o: Ptr<Tracked>) {
        {
            let __f = o.with(|__s| __s.v);
            self.with_mut(|__s| __s.v = __f);
        }
        {
            let __f = (o.with(|__s| __s.copies) + 1);
            self.with_mut(|__s| __s.copies = __f);
        }
        {
            let __f = o.with(|__s| __s.moves);
            self.with_mut(|__s| __s.moves = __f);
        }
    }
    fn move_from(&self, o: Ptr<Tracked>) {
        {
            let __f = o.with(|__s| __s.v);
            self.with_mut(|__s| __s.v = __f);
        }
        {
            let __f = o.with(|__s| __s.copies);
            self.with_mut(|__s| __s.copies = __f);
        }
        {
            let __f = (o.with(|__s| __s.moves) + 1);
            self.with_mut(|__s| __s.moves = __f);
        }
        field!(o, v).write(0);
    }
}
pub fn __cpp2rust_init_globals() {}
