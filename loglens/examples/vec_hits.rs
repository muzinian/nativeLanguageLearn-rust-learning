use std::collections::HashMap;

fn main() {
    let mut hits = Vec::<usize>::with_capacity(4);
    assert_eq!(hits.first(), None);
    hits.push(7);
    hits.push(12);
    assert_eq!(hits.get(1), Some(&12));
    assert_eq!(hits.len(), 2);
    assert_eq!(hits.pop(), Some(12));
    assert_eq!(hits.pop(), Some(7));
    assert_eq!(hits.get(1), None);
    assert_eq!(hits.pop(), None);

    let hits2: [usize; 4] = [2, 3, 4, 5];
    let tail = &hits2[2..];
    assert_eq!(tail.len(), 2);
    assert_eq!(tail.first(), Some(&4));

    let vecs = vec![3_usize, 9, 15];
    assert_eq!(count_at_or_after(&[7, 12, 20, 25], 20), 2);
    assert_eq!(count_at_or_after(&vecs, 3), 3);
    assert_eq!(count_at_or_after(&vecs, 10), 1);
    assert_eq!(count_at_or_after(&[7, 12, 20, 25][2..], 20), 2);
    assert_eq!(count_at_or_after(&[], 0), 0);
    assert_eq!(vecs, [3, 9, 15]);
    hashmap_count();

    borrowed_iteration();

    mutable_iteration();

    owned_iteration();

    custom_iteration();

    lazy_map_counts();

    closure_owned_text();

    take_limits();

    filter_take_order();
}

fn count_at_or_after(hits: &[usize], min: usize) -> usize {
    let mut count = 0;
    for hit in hits {
        if *hit >= min {
            count += 1;
        }
    }
    count
}

fn hashmap_count() {
    let levels = ["INFO", "WARN", "INFO", "ERROR", "WARN", "INFO"];
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for level in levels {
        let count = counts.entry(level).or_insert(0);
        *count += 1;
    }
    assert_eq!(counts.get("INFO"), Some(&3));
    assert_eq!(counts.get("WARN"), Some(&2));
    assert_eq!(counts.get("ERROR"), Some(&1));
    assert_eq!(counts.get("DEBUG"), None);
    assert_eq!(counts.len(), 3);
}

fn borrowed_iteration() {
    let hits = vec![7_usize, 12, 20];
    let mut first_cursor = hits.iter();
    let mut item = first_cursor.next();
    assert_eq!(item, Some(&7));
    item = first_cursor.next();
    assert_eq!(item, Some(&12));
    item = first_cursor.next();
    assert_eq!(item, Some(&20));
    item = first_cursor.next();
    assert_eq!(item, None);
    assert_eq!(hits.len(), 3);
    assert_eq!(hits, vec![7, 12, 20]);
    let mut second_cursor = hits.iter();
    item = second_cursor.next();
    assert_eq!(item, Some(&7));
}

fn mutable_iteration() {
    let mut hits = vec![7_usize, 12, 20];
    for hit in hits.iter_mut() {
        *hit += 1;
    }
    assert_eq!(hits, vec![8, 13, 21]);
    hits.push(30);

    assert_eq!(hits, vec![8, 13, 21, 30]);
}

fn owned_iteration() {
    let msgs = vec![String::from("retry"), String::from("failed")];
    let mut cursor = msgs.into_iter();
    if let Some(mut msg) = cursor.next() {
        msg.push_str(" done");
        assert_eq!("retry done", msg);
    } else {
        panic!("expected the first message");
    }
    assert_eq!(Some("failed".to_string()), cursor.next());
    assert_eq!(None, cursor.next());
}

struct Countdown {
    remaining: usize,
}

impl Iterator for Countdown {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            None
        } else {
            let temp = self.remaining;
            self.remaining -= 1;
            Some(temp)
        }
    }
}

fn custom_iteration() {
    let mut count_down = Countdown { remaining: 3 };
    assert_eq!(Some(3), count_down.next());
    assert_eq!(Some(2), count_down.next());
    assert_eq!(Some(1), count_down.next());
    assert_eq!(None, count_down.next());
    assert_eq!(None, count_down.next());

    let mut none = Countdown { remaining: 0 };
    assert_eq!(None, none.next());

    let mut count_down_4 = Countdown { remaining: 4 };
    assert_eq!(Some(4), count_down_4.next());
    let mut remaining = Vec::<usize>::new();
    for value in count_down_4 {
        remaining.push(value);
    }
    assert_eq!(vec![3, 2, 1], remaining);
    let mut for_count = Countdown { remaining: 4 };
    assert_eq!(Some(4), for_count.next());
    assert_eq!(3, for_count.count());
}

fn lazy_map_counts() {
    let hits = [3_usize, 7, 12];
    let mut converted = 0;
    {
        let _no_run = hits.iter().map(|item| {
            converted += 1;
            *item * 2
        });
        assert_eq!(converted, 0);
    }
    {
        let mut iter_two = hits.iter().map(|item| {
            converted += 1;
            *item * 2
        });
        assert_eq!(iter_two.next(), Some(6));
        assert_eq!(iter_two.next(), Some(14));
        assert_eq!(converted, 2);
    }
    {
        converted = 0;
        let mut iter_four = hits.iter().map(|item| {
            converted += 1;
            *item * 2
        });
        assert_eq!(iter_four.next(), Some(6));
        assert_eq!(iter_four.next(), Some(14));
        assert_eq!(iter_four.next(), Some(24));
        assert_eq!(iter_four.next(), None);

        assert_eq!(converted, 3);
    }
    assert_eq!(hits, [3_usize, 7, 12]);
}

fn closure_owned_text() {
    let retry_closure = {
        let text = String::from("retry");
        move || text.clone()
    };
    let mut first = retry_closure();
    let second = retry_closure();
    first.push_str(" done");
    let third = retry_closure();
    assert_eq!(first, "retry done".to_string());
    assert_eq!(second, "retry".to_string());
    assert_eq!(third, "retry".to_string());
}

fn take_limits() {
    let hits = [3_usize, 7, 12];
    {
        let mut converted = 0;
        let multi_two_only_two = |item: &usize| {
            converted += 1;
            *item * 2
        };
        let mut maps = hits.iter().map(multi_two_only_two).take(0);
        assert_eq!(maps.next(), None);
        assert_eq!(converted, 0);
    }

    {
        let mut converted = 0;
        let multi_two_only_two = |item: &usize| {
            converted += 1;
            *item * 2
        };
        let mut maps = hits.iter().map(multi_two_only_two).take(2);
        assert_eq!(maps.next(), Some(6));
        assert_eq!(maps.next(), Some(14));
        assert_eq!(maps.next(), None);

        assert_eq!(converted, 2);
    }

    {
        let mut converted = 0;
        let multi_two_only_two = |item: &usize| {
            converted += 1;
            *item * 2
        };
        let mut maps = hits.iter().map(multi_two_only_two).take(5);
        assert_eq!(maps.next(), Some(6));
        assert_eq!(maps.next(), Some(14));
        assert_eq!(maps.next(), Some(24));
        assert_eq!(maps.next(), None);
        assert_eq!(maps.next(), None);
        assert_eq!(converted, 3);
    }
    assert_eq!(hits, [3_usize, 7, 12]);
}

fn filter_take_order() {
    let hits = [3_usize, 7, 12, 15];
    {
        let mut converted: usize = 0;
        let mut filter_take_2 = hits
            .iter()
            .map(|item| {
                converted += 1;
                *item * 2
            })
            .filter(|item| *item >= 14)
            .take(2);
        assert_eq!(filter_take_2.next(), Some(14));
        assert_eq!(filter_take_2.next(), Some(24));
        assert_eq!(filter_take_2.next(), None);
        assert_eq!(converted, 3);
    }
    {
        let mut converted: usize = 0;
        let mut take_2_filter = hits
            .iter()
            .map(|item| {
                converted += 1;
                *item * 2
            })
            .take(2)
            .filter(|item| *item >= 14);
        assert_eq!(take_2_filter.next(), Some(14));
        assert_eq!(take_2_filter.next(), None);
        assert_eq!(take_2_filter.next(), None);

        assert_eq!(converted, 2);
    }
    assert_eq!(hits, [3, 7, 12, 15]);
}
