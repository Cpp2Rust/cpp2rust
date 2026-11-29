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
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom, CopyAssign, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub v: i32,
}
impl Counted {
    pub fn new(this: Ptr<Self>, mut v: i32) {
        this.write(Self { v: v });
    }
    pub fn copy_from(this: Ptr<Self>, o: Ptr<Counted>) {
        this.write(Self {
            v: o.with(|__s| __s.v),
        });
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Clone for Counted {
    fn clone(&self) -> Self {
        let __src: Value<Counted> = Rc::new(RefCell::new(Counted { v: self.v.clone() }));
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        Counted::copy_from(__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CopyAssign)]
#[byte_size(4)]
pub struct NonConst {
    #[offset(0)]
    pub mark: i32,
}
impl NonConst {
    pub fn new(this: Ptr<Self>) {
        this.write(Self { mark: 0 });
    }
    pub fn new_1(this: Ptr<Self>, o: Ptr<NonConst>) {
        this.write(Self {
            mark: (o.with(|__s| __s.mark) + 1),
        });
    }
    pub fn new_2(this: Ptr<Self>, o: Ptr<NonConst>) {
        this.write(Self {
            mark: (o.with(|__s| __s.mark) + 10),
        });
    }
}
impl Clone for NonConst {
    fn clone(&self) -> Self {
        let __src: Value<NonConst> = Rc::new(RefCell::new(NonConst {
            mark: self.mark.clone(),
        }));
        let __v: Value<NonConst> = Rc::new(RefCell::new(<NonConst>::zero_init()));
        NonConst::new_1(__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
impl Default for NonConst {
    fn default() -> Self {
        {
            {
                let __v: Value<NonConst> = Rc::new(RefCell::new(<NonConst>::zero_init()));
                NonConst::new(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom, CopyAssign, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct Ignored {
    #[offset(0)]
    pub v: i32,
}
impl Ignored {
    pub fn new(this: Ptr<Self>, mut v: i32) {
        this.write(Self { v: v });
    }
    pub fn copy_from(this: Ptr<Self>, _a0: Ptr<Ignored>) {
        this.write(Self { v: -1_i32 });
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Clone for Ignored {
    fn clone(&self) -> Self {
        let __src: Value<Ignored> = Rc::new(RefCell::new(Ignored { v: self.v.clone() }));
        let __v: Value<Ignored> = Rc::new(RefCell::new(<Ignored>::zero_init()));
        Ignored::copy_from(__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CopyAssign)]
#[byte_size(12)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(4)]
    pub c: Counted,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub arr: Box<[Counted]>,
}
impl Default for Holder {
    fn default() -> Self {
        {
            Holder {
                c: <Counted>::default(),
                arr: (0..2)
                    .map(|_| <Counted>::default())
                    .collect::<Box<[Counted]>>(),
            }
        }
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct Box_int_ {
    #[offset(0)]
    pub val: i32,
}
impl Box_int_ {
    pub fn new(this: Ptr<Self>, mut v: i32) {
        this.write(Self { val: v });
    }
    pub fn copy_from(this: Ptr<Self>, o: Ptr<Box_int_>) {
        this.write(Self {
            val: o.with(|__s| __s.val),
        });
    }
    pub fn move_from(this: Ptr<Self>, _a0: Ptr<Box_int_>) {
        this.write(Self {
            val: { (*_a0.upgrade().deref()).val },
        });
    }
}
impl Clone for Box_int_ {
    fn clone(&self) -> Self {
        let __src: Value<Box_int_> = Rc::new(RefCell::new(Box_int_ {
            val: self.val.clone(),
        }));
        let __v: Value<Box_int_> = Rc::new(RefCell::new(<Box_int_>::zero_init()));
        Box_int_::copy_from(__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, Default)]
#[byte_size(4)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(4)]
    pub box_: Box_int_,
}
impl Owner {
    pub fn move_from(this: Ptr<Self>, _a0: Ptr<Owner>) {
        this.write(Self {
            box_: {
                let __v: Value<Box_int_> = Rc::new(RefCell::new(<Box_int_>::zero_init()));
                Box_int_::move_from(__v.as_pointer(), { field_ptr!(_a0, box_) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        });
    }
}
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CppFrom, CopyAssign, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct OutOfLine {
    #[offset(0)]
    pub v: i32,
}
impl OutOfLine {
    pub fn new(this: Ptr<Self>, mut v: i32) {
        this.write(Self { v: v });
    }
    pub fn copy_from(this: Ptr<Self>, o: Ptr<OutOfLine>) {
        this.write(Self {
            v: (o.with(|__s| __s.v) + 100),
        });
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Clone for OutOfLine {
    fn clone(&self) -> Self {
        let __src: Value<OutOfLine> = Rc::new(RefCell::new(OutOfLine { v: self.v.clone() }));
        let __v: Value<OutOfLine> = Rc::new(RefCell::new(<OutOfLine>::zero_init()));
        OutOfLine::copy_from(__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
impl OutOfLine {}
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, CopyAssign)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub copied_from: i32,
}
impl Tracked {
    pub fn copy_from(this: Ptr<Self>, o: Ptr<Tracked>) {
        this.write(Self { copied_from: 0 });
        field!(o, copied_from).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
}
impl Clone for Tracked {
    fn clone(&self) -> Self {
        let __src: Value<Tracked> = Rc::new(RefCell::new(Tracked {
            copied_from: self.copied_from.clone(),
        }));
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        Tracked::copy_from(__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
impl Default for Tracked {
    fn default() -> Self {
        { Tracked { copied_from: 0 } }
    }
}
pub fn touch_1(mut t: Ptr<Tracked>) {
    field!(t, copied_from).with_mut(|__v| {
        __v.prefix_inc();
    });
}
pub fn by_value_2(mut c: Counted) -> i32 {
    return c.v;
}
pub fn make_3(mut v: i32) -> Counted {
    let c: Value<Counted> = Rc::new(RefCell::new({
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        Counted::new(__v.as_pointer(), { v });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    return {
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        Counted::copy_from(__v.as_pointer(), { c.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Counted> = Rc::new(RefCell::new({
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        Counted::new(__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut b: Counted = {
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        Counted::copy_from(__v.as_pointer(), { a.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    let mut c: Counted = {
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        Counted::copy_from(__v.as_pointer(), { a.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    let mut d: Counted = {
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        Counted::copy_from(__v.as_pointer(), { a.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((copies_0.with(|rc| *rc.borrow()) == 3));
    assert!(((b.v == 1) && (c.v == 1)) && (d.v == 1));
    assert!(
        (({
            by_value_2({
                let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
                Counted::copy_from(__v.as_pointer(), { a.as_pointer() });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 1)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 4));
    let mut e: Counted = ({ make_3(5) });
    assert!((e.v == 5));
    assert!((copies_0.with(|rc| *rc.borrow()) == 5));
    let mut f: Counted = {
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        Counted::new(__v.as_pointer(), { 6 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((f.v == 6));
    assert!((copies_0.with(|rc| *rc.borrow()) == 5));
    let g: Value<Counted> = Rc::new(RefCell::new({
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        Counted::new(__v.as_pointer(), { 7 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut h: Counted = {
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        Counted::copy_from(__v.as_pointer(), { g.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((h.v == 7));
    assert!((copies_0.with(|rc| *rc.borrow()) == 6));
    let hold: Value<Holder> = Rc::new(RefCell::new(Holder {
        c: {
            let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
            Counted::new(__v.as_pointer(), { 8 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        arr: Box::new([
            {
                let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
                Counted::new(__v.as_pointer(), { 9 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
                Counted::new(__v.as_pointer(), { 10 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ]),
    }));
    let mut hold2: Holder = (*hold.borrow()).clone();
    assert!(
        ((hold2.c.v == 8) && (hold2.arr[(0) as usize].v == 9)) && (hold2.arr[(1) as usize].v == 10)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 9));
    let mut vec_: Vec<Counted> = Vec::new();
    {
        let a0_clone = (*a.borrow()).clone();
        vec_.push(a0_clone)
    };
    assert!((vec_[0_usize].v == 1));
    assert!((copies_0.with(|rc| *rc.borrow()) == 10));
    let i1: Value<Ignored> = Rc::new(RefCell::new({
        let __v: Value<Ignored> = Rc::new(RefCell::new(<Ignored>::zero_init()));
        Ignored::new(__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut i2: Ignored = {
        let __v: Value<Ignored> = Rc::new(RefCell::new(<Ignored>::zero_init()));
        Ignored::copy_from(__v.as_pointer(), { i1.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!(({ ({ (*i1.borrow()).v } == 1) && (i2.v == -1_i32) }));
    assert!((copies_0.with(|rc| *rc.borrow()) == 11));
    let o: Value<Owner> = Rc::new(RefCell::new(Owner {
        box_: {
            let __v: Value<Box_int_> = Rc::new(RefCell::new(<Box_int_>::zero_init()));
            Box_int_::new(__v.as_pointer(), { 3 });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    }));
    let mut o2: Owner = {
        let __v: Value<Owner> = Rc::new(RefCell::new(<Owner>::zero_init()));
        Owner::move_from(__v.as_pointer(), { o.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((o2.box_.val == 3));
    let ol1: Value<OutOfLine> = Rc::new(RefCell::new({
        let __v: Value<OutOfLine> = Rc::new(RefCell::new(<OutOfLine>::zero_init()));
        OutOfLine::new(__v.as_pointer(), { 5 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut ol2: OutOfLine = {
        let __v: Value<OutOfLine> = Rc::new(RefCell::new(<OutOfLine>::zero_init()));
        OutOfLine::copy_from(__v.as_pointer(), { ol1.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((ol2.v == 105));
    assert!((copies_0.with(|rc| *rc.borrow()) == 12));
    let n: Value<NonConst> = Rc::new(RefCell::new({
        let __v: Value<NonConst> = Rc::new(RefCell::new(<NonConst>::zero_init()));
        NonConst::new(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut n1: NonConst = {
        let __v: Value<NonConst> = Rc::new(RefCell::new(<NonConst>::zero_init()));
        NonConst::new_1(__v.as_pointer(), { n.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    let cn: Value<NonConst> = Rc::new(RefCell::new({
        let __v: Value<NonConst> = Rc::new(RefCell::new(<NonConst>::zero_init()));
        NonConst::new(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut n2: NonConst = {
        let __v: Value<NonConst> = Rc::new(RefCell::new(<NonConst>::zero_init()));
        NonConst::new_2(__v.as_pointer(), { cn.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((n1.mark == 1));
    assert!((n2.mark == 10));
    let t1: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::default()));
    let t2: Value<Tracked> = Rc::new(RefCell::new({
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        Tracked::copy_from(__v.as_pointer(), { t1.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    ({ TrackedImpl::copy_assign(&t2.as_pointer(), t1.as_pointer()) });
    assert!(({ ({ (*t1.borrow()).copied_from } == 2) }));
    let ct: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::default()));
    let mut t3: Tracked = {
        let __v: Value<Tracked> = Rc::new(RefCell::new(<Tracked>::zero_init()));
        Tracked::copy_from(__v.as_pointer(), { ct.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    ({ touch_1((ct.as_pointer())) });
    assert!(({ ({ (*ct.borrow()).copied_from } == 2) }));
    return 0;
}
pub trait CountedImpl {
    fn copy_assign(&self, _a0: Ptr<Counted>) -> Ptr<Counted>;
}
impl CountedImpl for Ptr<Counted> {
    fn copy_assign(&self, _a0: Ptr<Counted>) -> Ptr<Counted> {
        field!((*self), v).write({ _a0.with(|__s| __s.v) });
        return (*self).clone();
    }
}
pub trait HolderImpl {
    fn copy_assign(&self, _a0: Ptr<Holder>) -> Ptr<Holder>;
}
impl HolderImpl for Ptr<Holder> {
    fn copy_assign(&self, _a0: Ptr<Holder>) -> Ptr<Holder> {
        ({
            let _arg0: Ptr<Counted> = field_ptr!(_a0, c);
            CountedImpl::copy_assign(&field_ptr!((*self), c), _arg0)
        });
        {
            let mut __tmp_0 = { (array_field_ptr!((*self), arr)).to_any() };
            __tmp_0.memcpy(&(array_field_ptr!(_a0, arr)).to_any(), 8_usize);
            (__tmp_0).clone()
        };
        return (*self).clone();
    }
}
pub trait IgnoredImpl {
    fn copy_assign(&self, _a0: Ptr<Ignored>) -> Ptr<Ignored>;
}
impl IgnoredImpl for Ptr<Ignored> {
    fn copy_assign(&self, _a0: Ptr<Ignored>) -> Ptr<Ignored> {
        field!((*self), v).write({ _a0.with(|__s| __s.v) });
        return (*self).clone();
    }
}
pub trait NonConstImpl {
    fn copy_assign(&self, _a0: Ptr<NonConst>) -> Ptr<NonConst>;
}
impl NonConstImpl for Ptr<NonConst> {
    fn copy_assign(&self, _a0: Ptr<NonConst>) -> Ptr<NonConst> {
        field!((*self), mark).write({ _a0.with(|__s| __s.mark) });
        return (*self).clone();
    }
}
pub trait OutOfLineImpl {
    fn copy_assign(&self, _a0: Ptr<OutOfLine>) -> Ptr<OutOfLine>;
}
impl OutOfLineImpl for Ptr<OutOfLine> {
    fn copy_assign(&self, _a0: Ptr<OutOfLine>) -> Ptr<OutOfLine> {
        field!((*self), v).write({ _a0.with(|__s| __s.v) });
        return (*self).clone();
    }
}
pub trait TrackedImpl {
    fn copy_assign(&self, o: Ptr<Tracked>) -> Ptr<Tracked>;
}
impl TrackedImpl for Ptr<Tracked> {
    fn copy_assign(&self, o: Ptr<Tracked>) -> Ptr<Tracked> {
        field!(o, copied_from).with_mut(|__v| {
            __v.prefix_inc();
        });
        return (*self).clone();
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
}
