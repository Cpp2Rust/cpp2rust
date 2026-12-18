// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f2(ret: Ptr<u32>, a0: u32) {
    ret.write(a0.next_power_of_two())
}

fn f3(ret: Ptr<u32>, a0: u32) {
    ret.write(a0.isolate_highest_one())
}

fn f5(ret: Ptr<u32>, a0: u32, a1: i32) {
    ret.write(a0.rotate_left(a1 as u32))
}

fn f6(ret: Ptr<u32>, a0: u32, a1: i32) {
    ret.write(a0.rotate_right(a1 as u32))
}
