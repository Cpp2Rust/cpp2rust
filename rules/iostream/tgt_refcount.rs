// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

// TODO: t2 and t3 should be translated to Ptr<dyn Traits>
fn t2() -> Ptr<std::fs::File> {
    Ptr::null()
}

fn t3() -> Ptr<std::fs::File> {
    Ptr::null()
}

fn t5() -> Ptr<std::fs::File> {
    Ptr::null()
}

fn t6() -> Ptr<std::fs::File> {
    Ptr::null()
}

fn f1() -> LvalueRef<::std::fs::File> {
    libcc2rs::cout().bind_lvalue()
}

fn f2() -> LvalueRef<::std::fs::File> {
    libcc2rs::cerr().bind_lvalue()
}

fn f3() -> LvalueRef<::std::fs::File> {
    libcc2rs::cin().bind_lvalue()
}

fn f4(a0: LvalueRef<::std::fs::File>) -> i32 {
    a0.as_pointer().with_mut(libcc2rs::istream_get)
}
