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
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Counted >>)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub v: i32,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Counted>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    Destructible,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<NonConst >)]
#[constructor(constructor_3, LvalueRef<Const<NonConst >>)]
#[byte_size(4)]
pub struct NonConst {
    #[offset(0)]
    pub mark: i32,
}
impl NonConst {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mark).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<NonConst>) {
        let o = o.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 1));
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<NonConst>>) {
        let o = o.as_pointer();
        field!(this, mark).write((o.with(|__s| __s.mark) + 10));
    }
}
impl Default for NonConst {
    fn default() -> Self {
        {
            {
                let __v: Value<NonConst> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                NonConst::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Ignored >>)]
#[byte_size(4)]
pub struct Ignored {
    #[offset(0)]
    pub v: i32,
}
impl Ignored {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Ignored>>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write(-1_i32);
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Swappable,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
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
impl Holder {}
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
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Default,
)]
#[memberwise(move_constructor)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Box_int_ >>)]
#[byte_size(4)]
pub struct Box_int_ {
    #[offset(0)]
    pub val: i32,
}
impl Box_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, val).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Box_int_>>) {
        let o = o.as_pointer();
        field!(this, val).write(o.with(|__s| __s.val));
    }
}
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Memberwise, Default,
)]
#[memberwise(copy_constructor, move_constructor)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(4)]
    pub box_: Box_int_,
}
impl Owner {}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    DefaultInitializable,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<OutOfLine >>)]
#[byte_size(4)]
pub struct OutOfLine {
    #[offset(0)]
    pub v: i32,
}
impl OutOfLine {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<OutOfLine>>) {
        let o = o.as_pointer();
        field!(this, v).write((o.with(|__s| __s.v) + 100));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl OutOfLine {}
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    Destructible,
    MoveConstructible,
    MoveAssignable,
    Swappable,
    Conversions,
)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<Tracked >>)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub copied_from: i32,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, copied_from).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) {
        let o = o.as_pointer();
        field!(this, copied_from).write(0);
        field!(o, copied_from).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
}
impl CopyAssignable for Tracked {
    fn copy_assign(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) -> Ptr<Tracked> {
        let o = o.as_pointer();
        field!(o, copied_from).with_mut(|__v| {
            __v.prefix_inc();
        });
        return (this).clone();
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
pub fn by_value_2(c: ParameterObject<Counted>) -> i32 {
    let c = c.as_pointer();
    return c.with(|__s| __s.v);
}
pub fn make_3(__return: Ptr<Counted>, mut v: i32) {
    object!(c, Counted::constructor_1(v));
    Counted::constructor_2(__return.clone(), LvalueRef::bind(c.as_pointer()));
    return;
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<SelfPtr >>)]
#[constructor(constructor_3, RvalueRef<SelfPtr >)]
#[byte_size(8)]
pub struct SelfPtr {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<SelfPtr>,
}
impl SelfPtr {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, self_).write((this).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<SelfPtr>>) {
        let _a0 = _a0.as_pointer();
        field!(this, self_).write((this).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<SelfPtr>) {
        let _a0 = _a0.as_pointer();
        field!(this, self_).write((this).clone());
    }
}
impl Default for SelfPtr {
    fn default() -> Self {
        {
            {
                let __v: Value<SelfPtr> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                SelfPtr::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(1)]
pub struct EmptyBase {}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Destructible, Memberwise, Swappable)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Derived {
    #[offset(0)]
    #[byte_size(4)]
    pub c: Counted,
}
impl Derived {
    pub fn constructor_1(this: Ptr<Self>) {
        Counted::constructor_1(field_ptr!(this, c), 20);
    }
}
impl Default for Derived {
    fn default() -> Self {
        {
            {
                let __v: Value<Derived> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Derived::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Counted::constructor_1(1));
    object!(b, Counted::constructor_2(LvalueRef::bind(a.as_pointer())));
    object!(c, Counted::constructor_2(LvalueRef::bind(a.as_pointer())));
    object!(d, Counted::constructor_2(LvalueRef::bind(a.as_pointer())));
    assert!((copies_0.with(|rc| *rc.borrow()) == 3));
    assert!(
        (({ (*b.borrow()).v } == 1) && ({ (*c.borrow()).v } == 1)) && ({ (*d.borrow()).v } == 1)
    );
    assert!(
        (({
            let _c: Value<Counted> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Counted::constructor_2(_c.as_pointer(), LvalueRef::bind(a.as_pointer()));
            by_value_2(ParameterObject::bind(_c.as_pointer()))
        }) == 1)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 4));
    object!(e, Counted, |e| ({ make_3(Ptr::clone(&e.clone()), 5,) }));
    assert!(({ (*e.borrow()).v } == 5));
    assert!((copies_0.with(|rc| *rc.borrow()) == 5));
    object!(f, Counted::constructor_1(6));
    assert!(({ (*f.borrow()).v } == 6));
    assert!((copies_0.with(|rc| *rc.borrow()) == 5));
    object!(g, Counted::constructor_1(7));
    object!(h, Counted::constructor_2(LvalueRef::bind(g.as_pointer())));
    assert!(({ (*h.borrow()).v } == 7));
    assert!((copies_0.with(|rc| *rc.borrow()) == 6));
    let hold: Value<Holder> = Rc::new(RefCell::new(Holder {
        c: {
            let __v: Value<Counted> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Counted::constructor_1(__v.as_pointer(), 8);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
        arr: Box::new([
            {
                let __v: Value<Counted> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Counted::constructor_1(__v.as_pointer(), 9);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            {
                let __v: Value<Counted> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Counted::constructor_1(__v.as_pointer(), 10);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        ]),
    }));
    object!(hold2, Holder, |hold2| {
        <Holder as CopyConstructible>::copy_constructor(
            hold2.clone(),
            LvalueRef::bind(hold.as_pointer()),
        )
    });
    assert!(
        (({ (*hold2.borrow()).c.v } == 8)
            && (array_elem!(hold2.as_pointer(), arr, 0).with(|__s| __s.v) == 9))
            && (array_elem!(hold2.as_pointer(), arr, 1).with(|__s| __s.v) == 10)
    );
    assert!((copies_0.with(|rc| *rc.borrow()) == 9));
    let vec_: Value<Vec<Counted>> = Rc::new(RefCell::new(Vec::new()));
    CopyConstructible::push_copied(&vec_.as_pointer(), a.as_pointer());
    assert!(({ (*vec_.borrow())[0_usize].v } == 1));
    assert!((copies_0.with(|rc| *rc.borrow()) == 10));
    object!(i1, Ignored::constructor_1(1));
    object!(i2, Ignored::constructor_2(LvalueRef::bind(i1.as_pointer())));
    assert!(({ (*i1.borrow()).v } == 1) && ({ (*i2.borrow()).v } == -1_i32));
    assert!((copies_0.with(|rc| *rc.borrow()) == 11));
    let o: Value<Owner> = Rc::new(RefCell::new(Owner {
        box_: {
            let __v: Value<Box_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Box_int_::constructor_1(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    }));
    object!(o2, Owner, |o2| {
        <Owner as MoveConstructible>::move_constructor(o2.clone(), RvalueRef::bind(o.as_pointer()))
    });
    assert!(({ (*o2.borrow()).box_.val } == 3));
    object!(ol1, OutOfLine::constructor_1(5));
    object!(
        ol2,
        OutOfLine::constructor_2(LvalueRef::bind(ol1.as_pointer()))
    );
    assert!(({ (*ol2.borrow()).v } == 105));
    assert!((copies_0.with(|rc| *rc.borrow()) == 12));
    object!(n, NonConst::constructor_1());
    object!(n1, NonConst::constructor_2(LvalueRef::bind(n.as_pointer())));
    object!(cn, NonConst::constructor_1());
    object!(
        n2,
        NonConst::constructor_3(LvalueRef::bind(cn.as_pointer()))
    );
    assert!(({ (*n1.borrow()).mark } == 1));
    assert!(({ (*n2.borrow()).mark } == 10));
    object!(t1, Tracked::constructor_1());
    object!(t2, Tracked::constructor_2(LvalueRef::bind(t1.as_pointer())));
    assign!(t2 = t1);
    assert!(({ (*t1.borrow()).copied_from } == 2));
    object!(ct, Tracked::constructor_1());
    object!(t3, Tracked::constructor_2(LvalueRef::bind(ct.as_pointer())));
    ({ touch_1((ct.as_pointer())) });
    assert!(({ (*ct.borrow()).copied_from } == 2));
    let mut before: i32 = copies_0.with(|rc| *rc.borrow());
    object!(der, Derived::constructor_1());
    object!(der2, Derived, |der2| {
        <Derived as CopyConstructible>::copy_constructor(
            der2.clone(),
            LvalueRef::bind(der.as_pointer()),
        )
    });
    assert!(({ (*der2.borrow()).c.v } == 20) && (copies_0.with(|rc| *rc.borrow()) == (before + 1)));
    let mut range: Vec<Counted> = {
        let __v: Value<Vec<Counted>> = Rc::new(RefCell::new(Vec::new()));
        let __it: Value<RandomAccessIterator<Counted>> =
            Rc::new(RefCell::new(vec_.decay().begin()));
        let __last: Value<RandomAccessIterator<Counted>> =
            Rc::new(RefCell::new(vec_.decay().end()));
        while ConvertibleTo::<bool>::convert_value(
            <RandomAccessIterator<Counted> as WeaklyEqualityComparableWith>::not_equal(
                LvalueRef::<Const<RandomAccessIterator<Counted>>>::bind(__it.as_pointer()),
                LvalueRef::<Const<RandomAccessIterator<Counted>>>::bind(__last.as_pointer()),
            ),
        ) {
            let __i = __v.borrow().len();
            __v.borrow_mut().push(ZeroInitialization::zero_init());
            ConstructibleFrom::construct(
                __v.as_pointer().decay().offset(__i),
                (LvalueRef::<Const<Counted>>::bind(
                    __it.borrow().iter_deref(),
                ),),
            );
            __it.borrow_mut().iter_inc();
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!((range[0_usize].v == 1) && (copies_0.with(|rc| *rc.borrow()) == (before + 2)));
    let selfs: Value<Vec<SelfPtr>> = Rc::new(RefCell::new(Vec::new()));
    selfs.with_mut(|__b0| {
        if 2_usize > (*__b0).capacity() as usize {
            let len_0 = (*__b0).len();
            (*__b0).reserve_exact(2_usize - len_0 as usize);
        }
    });
    {
        let __tmp_1: Value<SelfPtr> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            SelfPtr::constructor_1(__tmp_1.as_pointer());
            __tmp_1.as_pointer()
        },)
        {
            (__tmp_0,) => MoveConstructible::push_moved(&selfs.as_pointer(), (__tmp_0).clone()),
        }
    };
    object!(self_src, SelfPtr::constructor_1());
    CopyConstructible::push_copied(&selfs.as_pointer(), self_src.as_pointer());
    assert!(
        ({ { (*selfs.borrow())[0_usize].self_.clone() } } == { (selfs.decay().offset(0_usize)) })
            && ({ { (*selfs.borrow())[1_usize].self_.clone() } } == {
                (selfs.decay().offset(1_usize))
            })
    );
    let temps: Value<Vec<Counted>> = Rc::new(RefCell::new(Vec::new()));
    temps.with_mut(|__b0| {
        if 1_usize > (*__b0).capacity() as usize {
            let len_0 = (*__b0).len();
            (*__b0).reserve_exact(1_usize - len_0 as usize);
        }
    });
    {
        let __tmp_3: Value<Counted> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        match ({
            Counted::constructor_1(__tmp_3.as_pointer(), 30);
            __tmp_3.as_pointer()
        },)
        {
            (__tmp_2,) => MoveConstructible::push_moved(&temps.as_pointer(), (__tmp_2).clone()),
        }
    };
    assert!(
        ({ (*temps.borrow())[0_usize].v } == 30)
            && (copies_0.with(|rc| *rc.borrow()) == (before + 3))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
}
