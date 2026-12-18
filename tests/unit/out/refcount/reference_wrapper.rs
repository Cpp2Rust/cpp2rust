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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn set_0(ref_: ParameterObject<Ptr<i32>>, mut val: i32) {
    let ref_ = ref_.as_pointer();
    ({ (*ref_.upgrade().deref()) }).write(val);
}
pub fn read_1(ref_: ParameterObject<Ptr<i32>>) -> i32 {
    let ref_ = ref_.as_pointer();
    let r: Ptr<i32> = ({ (*ref_.upgrade().deref()) }).clone();
    return (r.read());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let i1: Value<i32> = Rc::new(RefCell::new(10));
    object!(ref_1, (Ptr<i32>), |ref_1| (ref_1.clone())
        .write(i1.as_pointer()));
    ({ (*ref_1.borrow()) }).write(20);
    let i2: Ptr<i32> = ({ (*ref_1.borrow()) }).clone();
    {
        i2.with_mut(|__v| *__v = *__v + 5)
    };
    write!(libcc2rs::cout(), "{:}\n", (*i1.borrow()),);
    let i3: Value<i32> = Rc::new(RefCell::new(1));
    let i4: Value<i32> = Rc::new(RefCell::new(2));
    object!(ref_3, (Ptr<i32>), |ref_3| (ref_3.clone())
        .write(i3.as_pointer()));
    object!(ref_4, (Ptr<i32>), |ref_4| (ref_4.clone())
        .write(i4.as_pointer()));
    ({ (*ref_3.borrow()) }).write((({ (*ref_4.borrow()) }).read()));
    write!(
        libcc2rs::cout(),
        "{:} {:}\n",
        (*i3.borrow()),
        (*i4.borrow()),
    );
    {
        temporary!(__tmp_0: Value<Ptr<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0,
                CopyConstructible::copy_constructor(
                    (__tmp_0.as_pointer()),
                    ({ (*ref_1.borrow()).clone() }).bind_lvalue_const()
                )
            );
            set_0(ParameterObject::bind(__tmp_0.as_pointer()), 99)
        })
    };
    {
        temporary!(__tmp_1: Value<Ptr<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        write!(
            libcc2rs::cout(),
            "{:} {:}\n",
            (*i1.borrow()),
            ({
                temporary!(
                    __tmp_1,
                    CopyConstructible::copy_constructor(
                        (__tmp_1.as_pointer()),
                        ({ (*ref_1.borrow()).clone() }).bind_lvalue_const()
                    )
                );
                read_1(ParameterObject::bind(__tmp_1.as_pointer()))
            }),
        );
    };
    let point: Value<Point> = Rc::new(RefCell::new(Point { x: 3, y: 4 }));
    object!(point_ref, (Ptr<Point>), |point_ref| (point_ref.clone())
        .write(point.as_pointer()));
    field!(({ (*point_ref.borrow()) }), x).write(30);
    field!(({ (*point_ref.borrow()) }), y).write(40);
    write!(libcc2rs::cout(), "{:} {:}\n", { (*point.borrow()).x }, {
        (*point.borrow()).y
    },);
    return 0;
}
pub fn __cpp2rust_init_globals() {}
