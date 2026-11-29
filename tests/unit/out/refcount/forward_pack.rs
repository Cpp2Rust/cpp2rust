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
pub fn forward_pack_4() -> i32 {
    let mut digits: i32 = 0;
    ();
    return digits;
}
pub fn forward_pack_5(args: Ptr<Tracked>) -> i32 {
    let mut digits: i32 = 0;
    let __rhs = ({ (digits * 10) } + { (({ chosen_overload_0((args).clone()) }) as i32) });
    digits = __rhs;
    return digits;
}
pub fn forward_pack_6(args: Ptr<Tracked>) -> i32 {
    let mut digits: i32 = 0;
    let __rhs = ({ (digits * 10) } + { (({ chosen_overload_1((args).clone()) }) as i32) });
    digits = __rhs;
    return digits;
}
pub fn forward_pack_7(
    args_0: Ptr<Tracked>,
    args_1: Ptr<Tracked>,
    args_2: Ptr<i32>,
    args_3: Ptr<i32>,
) -> i32 {
    let mut digits: i32 = 0;
    {
        let __rhs = ({ (digits * 10) } + { (({ chosen_overload_0((args_0).clone()) }) as i32) });
        digits = __rhs;
        {
            let __rhs =
                ({ (digits * 10) } + { (({ chosen_overload_1((args_1).clone()) }) as i32) });
            digits = __rhs;
            {
                let __rhs =
                    ({ (digits * 10) } + { (({ chosen_overload_2((args_2).clone()) }) as i32) });
                digits = __rhs;
                let __rhs =
                    ({ (digits * 10) } + { (({ chosen_overload_3((args_3).clone()) }) as i32) });
                digits = __rhs
            }
        }
    };
    return digits;
}
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, Default)]
#[byte_size(24)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(12)]
    pub a: Tracked,
    #[offset(12)]
    #[byte_size(12)]
    pub b: Tracked,
}
pub fn forward_pack_into_ctor_8(args_0: Ptr<Tracked>, args_1: Ptr<Tracked>) -> Pair {
    return {
        let __v: Value<Pair> = Rc::new(RefCell::new(<Pair>::zero_init()));
        PairImpl::new(&__v.as_pointer(), { (args_0).clone() }, {
            (args_1).clone()
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!((({ forward_pack_4() }) == 0));
    let a: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::new(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!((({ forward_pack_5(a.as_pointer(),) }) == (Overload_kLvalueOverload as i32)));
    assert!(({ ({ (*a.borrow()).v } == 1) }));
    assert!(
        (({
            let _args: Value<Tracked> = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::new(&__v.as_pointer(), { 2 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            forward_pack_6(_args.as_pointer())
        }) == (Overload_kRvalueOverload as i32))
    );
    let i: Value<i32> = Rc::new(RefCell::new(3));
    assert!(
        (({
            let _args_1: Value<Tracked> = Rc::new(RefCell::new({
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::new(&__v.as_pointer(), { 4 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            let _args_3: Value<i32> = Rc::new(RefCell::new(5));
            forward_pack_7(
                a.as_pointer(),
                _args_1.as_pointer(),
                i.as_pointer(),
                _args_3.as_pointer(),
            )
        }) == 1234)
    );
    assert!(({ ({ (*a.borrow()).v } == 1) }));
    assert!(({ ((*i.borrow()) == 3) }));
    let lhs: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        TrackedImpl::new(&__v.as_pointer(), { 6 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut p: Pair = ({
        let _args_1: Value<Tracked> = Rc::new(RefCell::new({
            let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
            TrackedImpl::new(&__v.as_pointer(), { 7 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        forward_pack_into_ctor_8(lhs.as_pointer(), _args_1.as_pointer())
    });
    assert!((p.a.v == 6));
    assert!((p.a.copies == 1));
    assert!((p.b.v == 7));
    assert!((p.b.copies == 0));
    assert!((p.b.moves == 1));
    assert!(({ ({ (*lhs.borrow()).v } == 6) }));
    return 0;
}
pub trait PairImpl {
    fn new(&self, x: Ptr<Tracked>, y: Ptr<Tracked>);
    fn move_from(&self, _a0: Ptr<Pair>);
}
impl PairImpl for Ptr<Pair> {
    fn new(&self, x: Ptr<Tracked>, y: Ptr<Tracked>) {
        {
            let __f = {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::copy_from(&__v.as_pointer(), { (x).clone() });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.a = __f);
        }
        {
            let __f = {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::move_from(&__v.as_pointer(), { (y).clone() });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.b = __f);
        }
    }
    fn move_from(&self, _a0: Ptr<Pair>) {
        {
            let __f = {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::move_from(&__v.as_pointer(), { field_ptr!(_a0, a) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.a = __f);
        }
        {
            let __f = {
                let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
                TrackedImpl::move_from(&__v.as_pointer(), { field_ptr!(_a0, b) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            self.with_mut(|__s| __s.b = __f);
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
