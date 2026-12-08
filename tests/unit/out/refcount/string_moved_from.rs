extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn print_moved_from_0(mut label: Ptr<i8>, from: Ptr<Vec<i8>>, to: Ptr<Vec<i8>>) {
    let sub: Value<Vec<i8>> = Rc::new(RefCell::new(from.with(|__s: &Vec<i8>| {
        let mut __tmp1 =
            __s[0_usize..::std::cmp::min(0_usize + 0_usize, __s.len().saturating_sub(1))].to_vec();
        __tmp1.push(0);
        __tmp1
    })));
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
pub fn return_local_1() -> Vec<i8> {
    let word: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"returned local").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    return {
        let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (Ptr::clone(&__v.as_pointer()))
            .write((word.as_pointer()).with_mut(|__v| std::mem::replace(__v, vec![0])));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn return_parameter_2(word: Vec<i8>) -> Vec<i8> {
    let word: Value<Vec<i8>> = Rc::new(RefCell::new(word));
    return {
        let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (Ptr::clone(&__v.as_pointer())).write(
            word.as_pointer()
                .with_mut(|__v| std::mem::replace(__v, vec![0])),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn return_reference_3(word: Ptr<Vec<i8>>) -> Vec<i8> {
    return {
        let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (Ptr::clone(&__v.as_pointer())).write(
            (word)
                .clone()
                .with_mut(|__v| std::mem::replace(__v, vec![0])),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn return_rvalue_reference_4(word: Ptr<Vec<i8>>) -> Vec<i8> {
    return {
        let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        (Ptr::clone(&__v.as_pointer())).write(
            (word)
                .clone()
                .with_mut(|__v| std::mem::replace(__v, vec![0])),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let empty: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    object!(from_empty, Vec<i8>, |from_empty| (Ptr::clone(
        &from_empty.clone()
    ))
    .write(
        empty
            .as_pointer()
            .with_mut(|__v| std::mem::replace(__v, vec![0]))
    ));
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"construct empty"),
            empty.as_pointer(),
            from_empty.as_pointer(),
        )
    });
    let word: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"hello").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    object!(from_word, Vec<i8>, |from_word| (Ptr::clone(
        &from_word.clone()
    ))
    .write(
        word.as_pointer()
            .with_mut(|__v| std::mem::replace(__v, vec![0]))
    ));
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"construct word"),
            word.as_pointer(),
            from_word.as_pointer(),
        )
    });
    let long_word: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes =
            Ptr::<i8>::from_string_literal(b"a string that does not fit in place").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let assigned: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"x").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    {
        (*assigned.borrow_mut()) = ({ std::mem::replace(&mut (*long_word.borrow_mut()), vec![0]) });
    };
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"assign long"),
            long_word.as_pointer(),
            assigned.as_pointer(),
        )
    });
    let short_word: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"ab").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let assigned_short: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    {
        (*assigned_short.borrow_mut()) =
            ({ std::mem::replace(&mut (*short_word.borrow_mut()), vec![0]) });
    };
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"assign short"),
            short_word.as_pointer(),
            assigned_short.as_pointer(),
        )
    });
    word.with_mut(|__b0| {
        (*__b0).pop();
        Ptr::<i8>::from_string_literal(b"again")
            .with_slice(5_usize, |__s| (*__b0).extend_from_slice(__s));
        (*__b0).push(0);
    });
    printf!(
        b"reuse: %zu %s\n",
        ((*word.borrow()).len() - 1),
        word.decay()
    );
    let local: Value<Vec<i8>> = Rc::new(RefCell::new(({ return_local_1() })));
    let parameter: Value<Vec<i8>> = Rc::new(RefCell::new(
        ({
            return_parameter_2({
                let mut __bytes =
                    Ptr::<i8>::from_string_literal(b"returned parameter").to_c_bytes();
                __bytes.push(0);
                __bytes
            })
        }),
    ));
    printf!(b"returns: %s %s\n", local.decay(), parameter.decay());
    let source: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"returned reference").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let reference: Value<Vec<i8>> =
        Rc::new(RefCell::new(({ return_reference_3(source.as_pointer()) })));
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"return reference"),
            source.as_pointer(),
            reference.as_pointer(),
        )
    });
    source.with_mut(|__b0| {
        (*__b0).pop();
        Ptr::<i8>::from_string_literal(b"rvalue reference")
            .with_slice(16_usize, |__s| (*__b0).extend_from_slice(__s));
        (*__b0).push(0);
    });
    let rvalue_reference: Value<Vec<i8>> = Rc::new(RefCell::new(
        ({ return_rvalue_reference_4(source.as_pointer()) }),
    ));
    ({
        print_moved_from_0(
            Ptr::<i8>::from_string_literal(b"return rvalue reference"),
            source.as_pointer(),
            rvalue_reference.as_pointer(),
        )
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
