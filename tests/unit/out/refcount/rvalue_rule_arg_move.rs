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
#[derive(
    TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise, Swappable,
)]
#[memberwise(copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Elem >>)]
#[constructor(constructor_3, RvalueRef<Elem >)]
#[byte_size(4)]
pub struct Elem {
    #[offset(0)]
    pub v: i32,
}
impl Elem {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Elem>>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Elem>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<Elem>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), 4_usize);
    object!(a, Elem::constructor_1(1));
    object!(b, Elem::constructor_1(2));
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<Elem> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<Elem> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Elem>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert_rvalue(
                (v.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_0,
                    CopyConstructible::copy_constructor(
                        (__tmp_0.as_pointer()),
                        (temporary!(
                            __tmp_1,
                            (__tmp_1.as_pointer())
                                .write(CxxVector::end((v.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const()
                    )
                ))
                .bind_parameter_object(),
                (a.as_pointer()).bind_rvalue(),
            ));
        }
    };
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<Elem> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<Elem> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Elem>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            (__v.as_pointer()).write(CxxVector::insert(
                (v.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_2,
                    CopyConstructible::copy_constructor(
                        (__tmp_2.as_pointer()),
                        (temporary!(
                            __tmp_3,
                            (__tmp_3.as_pointer())
                                .write(CxxVector::end((v.as_pointer()).bind_lvalue()))
                        ))
                        .bind_lvalue_const()
                    )
                ))
                .bind_parameter_object(),
                (b.as_pointer()).bind_lvalue_const(),
            ));
        }
    };
    let mut ok: bool = (((copies_0.with(|rc| *rc.borrow()) == 1)
        && (moves_1.with(|rc| *rc.borrow()) == 1))
        && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.v)
            == 1))
        && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.v)
            == 2);
    let mut pa: Ptr<Elem> = (a.as_pointer());
    printf!(
        b"%d %d %d\n",
        copies_0.with(|rc| *rc.borrow()),
        moves_1.with(|rc| *rc.borrow()),
        pa.with(|__s| __s.v)
    );
    return if ok { 0 } else { 1 };
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
