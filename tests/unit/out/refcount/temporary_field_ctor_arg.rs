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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
}
impl Outer {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, values)));
    }
}
pub fn make_0(__return: Ptr<Outer>) {
    {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<i32> >);
        {
            Constructor::constructor(
                (field_ptr!(__return.clone(), values)),
                (({
                    temporary!(
                        __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                            {
                                temporary!(
                                    __tmp_1 = Rc::new(RefCell::new(Box::new([1, 2, 3, 4,])))
                                );
                                __tmp_1.decay()
                            },
                            4
                        )))
                    );
                    __tmp_0.as_pointer()
                })
                .bind_parameter_object(),),
            );
        }
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable)]
#[byte_size(4)]
pub struct H {
    #[offset(0)]
    pub last: i32,
}
impl H {
    pub fn constructor_1(this: Ptr<Self>, values: LvalueRef<Const<CxxVector<i32>>>) {
        let values = values.as_pointer();
        field!(this, last).write(
            (CxxVector::element_const(((values).clone()).bind_lvalue_const(), 3_usize).read()),
        );
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(h, H, |h| {
        temporary!(__tmp_3: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        H::constructor_1(
            h.clone(),
            LvalueRef::bind(
                (match {
                    temporary!(__tmp_3, ({ make_0(__tmp_3.as_pointer(),) }));
                    __tmp_3.as_pointer()
                } {
                    __tmp_2 => field_ptr!(__tmp_2, values),
                }),
            ),
        )
    });
    printf!(b"%d\n", { (*h.borrow()).last });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
