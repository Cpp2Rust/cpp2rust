// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t3<T1>() -> Ptr<::std::fs::File> {
    Ptr::null()
}

fn t5() -> Ptr<::std::fs::File> {
    Ptr::null()
}

fn f2(ret: Ptr<Ptr<::std::fs::File>>, a0: Ptr<::std::fs::File>) {
    ret.write(a0)
}

fn f3(ret: Ptr<Ptr<::std::fs::File>>, a0: LvalueRef<::std::fs::File>) {
    ret.write(a0.as_pointer())
}

fn f4(a0: Ptr<::std::fs::File>) -> Ptr<::std::fs::File> {
    a0
}

fn f6(ret: Ptr<::std::fs::File>, a0: ::std::fs::File) {
    ret.write(a0.try_clone().unwrap())
}

fn f7(ret: Ptr<Ptr<::std::fs::File>>, a0: Ptr<::std::fs::File>) {
    ret.write(a0)
}

fn f8(ret: Ptr<Ptr<::std::fs::File>>, a0: Ptr<::std::fs::File>) {
    ret.write(a0)
}

fn f1(ret: Ptr<::std::fs::File>, a0: Ptr<i8>) {
    ret.write(
        a0.with_c_os_str(|__path| ::std::fs::File::create(__path))
            .expect("Failed to open file"),
    )
}

fn f5(ret: Ptr<::std::fs::File>, a0: Ptr<i8>) {
    ret.write(
        a0.with_c_os_str(|__path| ::std::fs::File::open(__path))
            .expect("Failed to open file"),
    )
}
