// Copyright 2026 The smallvec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

type Small = smallvec::SmallVec<u32, 8>;

fn main() {
    times::all();
}
