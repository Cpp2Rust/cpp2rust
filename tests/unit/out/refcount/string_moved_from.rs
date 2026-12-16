extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn print_moved_from_0(
    mut label: Ptr<i8>,
    from: LvalueRef<Const<Vec<i8>>>,
    to: LvalueRef<Const<Vec<i8>>>,
) {
    let from = from.as_pointer();
    let to = to.as_pointer();
    let sub: Value<Vec<i8>> = Rc::new(RefCell::new(from.with(|__s: &Vec<i8>| {
        let mut __tmp1 =
            __s[0_usize..::std::cmp::min(0_usize + 0_usize, __s.len().saturating_sub(1))].to_vec();
        __tmp1.push(0);
        __tmp1
    })));
    let _dtor_sub =
        std::mem::DropGuard::new(sub.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    printf!(
        b"%s: %zu %zu %d %zu %d [%s]\n",
        (label).clone(),
        ((*from.upgrade().deref()).len() - 1),
        ((*sub.borrow()).len() - 1),
        ((elem!(from.decay(), 0).read()) as i32),
        ((*to.upgrade().deref()).len() - 1),
        ((elem!(sub.decay(), 0).read()) as i32),
        to.decay()
    );
}
pub fn return_local_1(__return: Ptr<Vec<i8>>) {
    let word: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"returned local")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_word =
        std::mem::DropGuard::new(word.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    (__return.clone()).write((word.as_pointer()).with_mut(|__v| std::mem::replace(__v, vec![0])));
    return;
}
pub fn return_parameter_2(__return: Ptr<Vec<i8>>, word: ParameterObject<Vec<i8>>) {
    let word = word.as_pointer();
    (__return.clone()).write(
        (word)
            .clone()
            .with_mut(|__v| std::mem::replace(__v, vec![0])),
    );
    return;
}
pub fn return_reference_3(__return: Ptr<Vec<i8>>, word: LvalueRef<Vec<i8>>) {
    let word = word.as_pointer();
    (__return.clone()).write(
        (word)
            .clone()
            .with_mut(|__v| std::mem::replace(__v, vec![0])),
    );
    return;
}
pub fn return_rvalue_reference_4(__return: Ptr<Vec<i8>>, word: RvalueRef<Vec<i8>>) {
    let word = word.as_pointer();
    (__return.clone()).write(
        (word)
            .clone()
            .with_mut(|__v| std::mem::replace(__v, vec![0])),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let empty: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_empty =
        std::mem::DropGuard::new(empty.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    object!(from_empty, (Vec<i8>), |from_empty| (from_empty.clone())
        .write(
            empty
                .as_pointer()
                .with_mut(|__v| std::mem::replace(__v, vec![0]))
        ));
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"construct empty")
                .decay()
                .cast_mut(),
            LvalueRef::bind(empty.as_pointer()),
            LvalueRef::bind(from_empty.as_pointer()),
        )
    });
    let word: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"hello")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_word =
        std::mem::DropGuard::new(word.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    object!(from_word, (Vec<i8>), |from_word| (from_word.clone()).write(
        word.as_pointer()
            .with_mut(|__v| std::mem::replace(__v, vec![0]))
    ));
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"construct word")
                .decay()
                .cast_mut(),
            LvalueRef::bind(word.as_pointer()),
            LvalueRef::bind(from_word.as_pointer()),
        )
    });
    let long_word: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"a string that does not fit in place")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_long_word = std::mem::DropGuard::new(long_word.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    let assigned: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"x")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_assigned = std::mem::DropGuard::new(assigned.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    {
        (*assigned.borrow_mut()) = ({ std::mem::replace(&mut (*long_word.borrow_mut()), vec![0]) });
    };
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"assign long")
                .decay()
                .cast_mut(),
            LvalueRef::bind(long_word.as_pointer()),
            LvalueRef::bind(assigned.as_pointer()),
        )
    });
    let short_word: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"ab")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_short_word = std::mem::DropGuard::new(short_word.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    let assigned_short: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_assigned_short = std::mem::DropGuard::new(assigned_short.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    {
        (*assigned_short.borrow_mut()) =
            ({ std::mem::replace(&mut (*short_word.borrow_mut()), vec![0]) });
    };
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"assign short")
                .decay()
                .cast_mut(),
            LvalueRef::bind(short_word.as_pointer()),
            LvalueRef::bind(assigned_short.as_pointer()),
        )
    });
    word.with_mut(|__b0| {
        (*__b0).pop();
        Ptr::<i8>::from_string_literal(b"again")
            .decay()
            .cast_mut()
            .with_slice(5_usize, |__s| (*__b0).extend_from_slice(__s));
        (*__b0).push(0);
    });
    printf!(
        b"reuse: %zu %s\n",
        ((*word.borrow()).len() - 1),
        word.decay()
    );
    object!(local, (Vec<i8>), |local| ({
        return_local_1(local.clone())
    }));
    object!(parameter, (Vec<i8>), |parameter| {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    let mut __bytes = Ptr::<i8>::from_string_literal(b"returned parameter")
                        .decay()
                        .cast_mut()
                        .to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            return_parameter_2(
                parameter.clone(),
                ParameterObject::bind(__tmp_0.as_pointer()),
            )
        })
    });
    printf!(b"returns: %s %s\n", local.decay(), parameter.decay());
    let source: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"returned reference")
            .decay()
            .cast_mut()
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_source = std::mem::DropGuard::new(source.clone(), |__p| {
        Destructible::destroy(__p.as_pointer())
    });
    object!(reference, (Vec<i8>), |reference| ({
        return_reference_3(reference.clone(), LvalueRef::bind(source.as_pointer()))
    }));
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"return reference")
                .decay()
                .cast_mut(),
            LvalueRef::bind(source.as_pointer()),
            LvalueRef::bind(reference.as_pointer()),
        )
    });
    source.with_mut(|__b0| {
        (*__b0).pop();
        Ptr::<i8>::from_string_literal(b"rvalue reference")
            .decay()
            .cast_mut()
            .with_slice(16_usize, |__s| (*__b0).extend_from_slice(__s));
        (*__b0).push(0);
    });
    object!(rvalue_reference, (Vec<i8>), |rvalue_reference| ({
        return_rvalue_reference_4(
            rvalue_reference.clone(),
            RvalueRef::bind(source.as_pointer()),
        )
    }));
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"return rvalue reference")
                .decay()
                .cast_mut(),
            LvalueRef::bind(source.as_pointer()),
            LvalueRef::bind(rvalue_reference.as_pointer()),
        )
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
