//! `std::sort` of the GNU C++ library.
//!
//! It is not stable: the order of elements which compare as equal depends on the
//! algorithm.  Lines which meet in a corner are hit at the same distance, and
//! which one comes first decides what happens.  So this is the same algorithm,
//! from `bits/stl_algo.h` and `bits/stl_heap.h`, and not `sort_by`.

const THRESHOLD: usize = 16;

/// Sorts the elements as `std::sort` does.
pub fn std_sort<T: Copy>(v: &mut [T], less: impl Fn(&T, &T) -> bool) {
    if !v.is_empty() {
        let depth_limit = v.len().ilog2() * 2;
        introsort_loop(v, depth_limit, &less);
        final_insertion_sort(v, &less);
    }
}

fn introsort_loop<T: Copy>(v: &mut [T], depth_limit: u32, less: &impl Fn(&T, &T) -> bool) {
    let mut last = v.len();
    let mut depth_limit = depth_limit;
    while last > THRESHOLD {
        if depth_limit == 0 {
            heap_sort(&mut v[..last], less);
            return;
        }
        depth_limit -= 1;
        let cut = unguarded_partition_pivot(&mut v[..last], less);
        introsort_loop(&mut v[cut..last], depth_limit, less);
        last = cut;
    }
}

fn unguarded_partition_pivot<T: Copy>(v: &mut [T], less: &impl Fn(&T, &T) -> bool) -> usize {
    let (a, b, c) = (1, v.len() / 2, v.len() - 1);
    // move the median to the first place
    let median = if less(&v[a], &v[b]) {
        if less(&v[b], &v[c]) {
            b
        } else if less(&v[a], &v[c]) {
            c
        } else {
            a
        }
    } else if less(&v[a], &v[c]) {
        a
    } else if less(&v[b], &v[c]) {
        c
    } else {
        b
    };
    v.swap(0, median);

    let (mut first, mut last) = (1, v.len());
    loop {
        while less(&v[first], &v[0]) {
            first += 1;
        }
        last -= 1;
        while less(&v[0], &v[last]) {
            last -= 1;
        }
        if first >= last {
            return first;
        }
        v.swap(first, last);
        first += 1;
    }
}

fn final_insertion_sort<T: Copy>(v: &mut [T], less: &impl Fn(&T, &T) -> bool) {
    for i in 1..v.len() {
        if i < THRESHOLD && less(&v[i], &v[0]) {
            v[..=i].rotate_right(1);
        } else {
            let value = v[i];
            let mut hole = i;
            while less(&value, &v[hole - 1]) {
                v[hole] = v[hole - 1];
                hole -= 1;
            }
            v[hole] = value;
        }
    }
}

fn heap_sort<T: Copy>(v: &mut [T], less: &impl Fn(&T, &T) -> bool) {
    let len = v.len();
    for parent in (0..=(len - 2) / 2).rev() {
        let value = v[parent];
        adjust_heap(v, parent, len, value, less);
    }
    for last in (1..len).rev() {
        let value = v[last];
        v[last] = v[0];
        adjust_heap(v, 0, last, value, less);
    }
}

fn adjust_heap<T: Copy>(
    v: &mut [T],
    top: usize,
    len: usize,
    value: T,
    less: &impl Fn(&T, &T) -> bool,
) {
    let mut hole = top;
    let mut child = top;
    while child < (len - 1) / 2 {
        child = 2 * (child + 1);
        if less(&v[child], &v[child - 1]) {
            child -= 1;
        }
        v[hole] = v[child];
        hole = child;
    }
    if len & 1 == 0 && child == (len - 2) / 2 {
        child = 2 * (child + 1);
        v[hole] = v[child - 1];
        hole = child - 1;
    }
    // push the value up again
    while hole > top && less(&v[(hole - 1) / 2], &value) {
        v[hole] = v[(hole - 1) / 2];
        hole = (hole - 1) / 2;
    }
    v[hole] = value;
}
