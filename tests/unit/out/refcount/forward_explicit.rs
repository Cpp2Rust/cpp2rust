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
pub const Overload_kIntLvalueOverload: Overload = 3;
pub const Overload_kIntRvalueOverload: Overload = 4;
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
pub fn chosen_overload_2(_a0: Ptr<i32>) -> Overload {
    return Overload_kIntLvalueOverload;
}
pub fn chosen_overload_3(_a0: Ptr<i32>) -> Overload {
    return Overload_kIntRvalueOverload;
}
pub fn copy_or_move_into_param_4(t: Tracked) -> Tracked {
    let t: Value<Tracked> = Rc::new(RefCell::new(t));
    return {
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::move_from(&__v.as_pointer(), { t.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::new(&__v.as_pointer(), { 5 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        ((({ chosen_overload_0(a.as_pointer(),) }) as i32) == (Overload_kLvalueOverload as i32))
    );
    assert!(({ ({ (*a.borrow()).v } == 5) }));
    assert!(
        ((({ chosen_overload_1(a.as_pointer(),) }) as i32) == (Overload_kRvalueOverload as i32))
    );
    assert!(({ ({ (*a.borrow()).v } == 5) }));
    let b: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::new(&__v.as_pointer(), { 6 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut moved: Tracked = ({
        copy_or_move_into_param_4({
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::move_from(&__v.as_pointer(), { b.as_pointer() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    assert!((moved.v == 6));
    assert!((moved.copies == 0));
    assert!((moved.moves == 2));
    assert!(({ ({ (*b.borrow()).v } == 0) }));
    let c: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::new(&__v.as_pointer(), { 7 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut copied: Tracked = ({
        copy_or_move_into_param_4({
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::copy_from(&__v.as_pointer(), { c.as_pointer() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    assert!((copied.v == 7));
    assert!((copied.copies == 1));
    assert!((copied.moves == 1));
    assert!(({ ({ (*c.borrow()).v } == 7) }));
    let i: Value<i32> = Rc::new(RefCell::new(8));
    assert!(
        ((({ chosen_overload_2(i.as_pointer(),) }) as i32) == (Overload_kIntLvalueOverload as i32))
    );
    assert!(
        ((({ chosen_overload_3(i.as_pointer(),) }) as i32) == (Overload_kIntRvalueOverload as i32))
    );
    assert!(
        ((({ chosen_overload_3(i.as_pointer(),) }) as i32) == (Overload_kIntRvalueOverload as i32))
    );
    assert!(({ ((*i.borrow()) == 8) }));
    return 0;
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
