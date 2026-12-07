extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(12)]
pub struct p6_array_of_pointers_to_data_members_HasThreeInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
    #[offset(8)]
    pub third: i32,
}
pub fn test_0() {
    let members: Value<Box<[DataMemberPointer]>> = Rc::new(RefCell::new(Box::new([
        DataMemberPointer::from_offset(offset_of_field!(
            p6_array_of_pointers_to_data_members_HasThreeInts,
            third
        ) as isize),
        DataMemberPointer::from_offset(offset_of_field!(
            p6_array_of_pointers_to_data_members_HasThreeInts,
            first
        ) as isize),
        DataMemberPointer::from_offset(offset_of_field!(
            p6_array_of_pointers_to_data_members_HasThreeInts,
            second
        ) as isize),
    ])));
    let obj: Value<p6_array_of_pointers_to_data_members_HasThreeInts> = Rc::new(RefCell::new(
        p6_array_of_pointers_to_data_members_HasThreeInts {
            first: 4,
            second: 5,
            third: 6,
        },
    ));
    assert!(
        ({
            (((obj.as_pointer())
                .member::<i32>((*members.borrow())[(0) as usize])
                .read())
                == 6)
        })
    );
    assert!(
        ({
            (((obj.as_pointer())
                .member::<i32>((*members.borrow())[(1) as usize])
                .read())
                == 4)
        })
    );
    assert!(
        ({
            (((obj.as_pointer())
                .member::<i32>((*members.borrow())[(2) as usize])
                .read())
                == 5)
        })
    );
    let element: Value<Ptr<DataMemberPointer>> = Rc::new(RefCell::new(members.decay()));
    assert!(
        ({ ({ (*element.borrow()).offset((1) as isize) } == { (members.decay().offset(1)) }) })
    );
    assert!(
        ({
            (((obj.as_pointer())
                .member::<i32>((elem!((*element.borrow()), 1).read()))
                .read())
                == 4)
        })
    );
    PrefixIncrement::prefix_increment((element.as_pointer()).bind_lvalue());
    PrefixIncrement::prefix_increment((element.as_pointer()).bind_lvalue());
    assert!(({ ({ (*element.borrow()).clone() } == { (members.decay().offset(2)) }) }));
    assert!(
        ({
            (((obj.as_pointer())
                .member::<i32>(((*element.borrow()).read()))
                .read())
                == 5)
        })
    );
    (*members.borrow_mut())[(2) as usize] = DataMemberPointer::from_offset(offset_of_field!(
        p6_array_of_pointers_to_data_members_HasThreeInts,
        third
    ) as isize);
    assert!(
        ({
            (((obj.as_pointer())
                .member::<i32>(((*element.borrow()).read()))
                .read())
                == 6)
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
