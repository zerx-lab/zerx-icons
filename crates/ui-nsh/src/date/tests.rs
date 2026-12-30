use super::*;

fn day(text: &str) -> Day {
    Day::parse(text).unwrap()
}

#[test]
fn every_day_of_four_centuries_round_trips_and_follows_the_one_before() {
    let mut previous = (1899, 12, 31);
    for n in day("1900-01-01").0..day("2300-01-01").0 {
        let (year, month, date) = Day(n).ymd();
        assert_eq!(Day::from_ymd(year, month, date), Day(n));
        let expected = if previous.2 < days_in_month(previous.0, previous.1) {
            (previous.0, previous.1, previous.2 + 1)
        } else if previous.1 < 12 {
            (previous.0, previous.1 + 1, 1)
        } else {
            (previous.0 + 1, 1, 1)
        };
        assert_eq!((year, month, date), expected);
        previous = expected;
    }
    assert_eq!(day("2026-12-30").weekday(), 3);
}

#[test]
fn dates_that_do_not_exist_are_rejected() {
    for text in ["2026-02-29", "2026-13-01", "2026-00-10", "2026-4-01", "2026/04/01", ""] {
        assert_eq!(Day::parse(text), None, "{text}");
    }
    assert_eq!(day("2028-02-29").iso(), "2028-02-29");
}

#[test]
fn adding_months_stops_at_the_end_of_a_shorter_month() {
    assert_eq!(day("2026-01-31").add_months(1).iso(), "2026-02-28");
    assert_eq!(day("2028-01-31").add_months(1).iso(), "2028-02-29");
    assert_eq!(day("2026-03-31").add_months(-1).iso(), "2026-02-28");
    assert_eq!(day("2026-12-15").add_months(1).iso(), "2027-01-15");
    assert_eq!(day("2026-01-15").add_months(-13).iso(), "2024-12-15");
}

#[test]
fn a_month_grid_starts_on_the_asked_weekday() {
    let sunday = month_weeks(day("2026-10-01"), 0);
    assert_eq!(sunday[0][0].iso(), "2026-09-27");
    assert_eq!(sunday.len(), 5);
    let monday = month_weeks(day("2026-10-01"), 1);
    assert_eq!(monday[0][0].iso(), "2026-09-28");
    // 2026 年 2 月从周日起正好四行,2026 年 8 月六行
    assert_eq!(month_weeks(day("2026-02-01"), 0).len(), 4);
    assert_eq!(month_weeks(day("2026-08-01"), 0).len(), 6);
}

#[test]
fn week_numbers_follow_the_year_that_owns_the_week() {
    assert_eq!(iso_week(day("2026-12-28")), 53);
    assert_eq!(iso_week(day("2027-01-03")), 53);
    assert_eq!(iso_week(day("2027-01-04")), 1);
    assert_eq!(locale_week_number(day("2026-12-31"), 0), 1);
}

#[test]
fn reversed_bounds_mean_the_days_between_them() {
    let inside = Matcher::Outside {
        before: Some(day("2026-10-20")),
        after: Some(day("2026-10-10")),
    };
    assert!(inside.matches(day("2026-10-15")));
    assert!(!inside.matches(day("2026-10-20")));
    let outside = Matcher::Outside {
        before: Some(day("2026-10-10")),
        after: Some(day("2026-10-20")),
    };
    assert!(outside.matches(day("2026-10-09")));
    assert!(!outside.matches(day("2026-10-15")));
}

#[test]
fn only_available_days_that_are_not_booked_can_be_picked() {
    let rules = Availability {
        booked: vec![Matcher::On(day("2026-10-06"))],
        available: Some(vec![Matcher::Weekdays(vec![1, 2, 3, 4, 5])]),
        ..Availability::default()
    };
    assert!(rules.unavailable(day("2026-10-06")));
    assert!(rules.unavailable(day("2026-10-10")));
    assert!(!rules.unavailable(day("2026-10-07")));
    assert!(rules.range_blocked(day("2026-10-05"), day("2026-10-07")));
}

fn range(from: &str, to: Option<&str>) -> Range {
    Range {
        from: day(from),
        to: to.map(day),
    }
}

#[test]
fn a_range_is_ordered_whatever_end_is_picked_first() {
    let free = Availability::default();
    let (first, picking) = pick_range(None, false, day("2026-10-20"), PickRules::default(), &free);
    assert_eq!((first, picking), (Some(range("2026-10-20", None)), true));
    let (done, picking) =
        pick_range(first, picking, day("2026-10-12"), PickRules::default(), &free);
    assert_eq!(
        (done, picking),
        (Some(range("2026-10-12", Some("2026-10-20"))), false)
    );
    // 下一下开新范围
    let (next, picking) =
        pick_range(done, picking, day("2026-10-25"), PickRules::default(), &free);
    assert_eq!((next, picking), (Some(range("2026-10-25", None)), true));
}

#[test]
fn a_range_end_that_breaks_the_rules_starts_over_from_it() {
    let start = Some(range("2026-10-10", None));
    let rules = PickRules {
        required: false,
        min: 2,
        max: 5,
    };
    let free = Availability::default();
    for end in ["2026-10-11", "2026-10-17"] {
        assert_eq!(
            pick_range(start, true, day(end), rules, &free),
            (Some(range(end, None)), true),
            "{end}"
        );
    }
    let booked = Availability {
        booked: vec![Matcher::On(day("2026-10-12"))],
        ..Availability::default()
    };
    assert_eq!(
        pick_range(start, true, day("2026-10-14"), rules, &booked),
        (Some(range("2026-10-14", None)), true)
    );
    // 有最少晚数时再点起点是清空
    assert_eq!(pick_range(start, true, day("2026-10-10"), rules, &free), (None, false));
    // 没有时是单日范围,再点它清空
    let one = pick_range(start, true, day("2026-10-10"), PickRules::default(), &free);
    assert_eq!(one, (Some(range("2026-10-10", Some("2026-10-10"))), false));
    assert_eq!(
        pick_range(one.0, false, day("2026-10-10"), PickRules::default(), &free),
        (None, false)
    );
}

#[test]
fn picking_the_selected_day_again_clears_it_unless_required() {
    let chosen = Some(day("2026-10-10"));
    assert_eq!(pick_single(chosen, day("2026-10-10"), false), None);
    assert_eq!(pick_single(chosen, day("2026-10-10"), true), chosen);
}

#[test]
fn keys_step_over_unavailable_days_and_stop_at_the_bounds() {
    let rules = Availability {
        disabled: vec![Matcher::Weekdays(vec![0, 6])],
        ..Availability::default()
    };
    let go = |from: &str, key: &str, options: Moving| {
        move_date(day(from), key, options, &rules).map(Day::iso)
    };
    let plain = Moving::default();
    // 周五向右跳过周末
    assert_eq!(go("2026-10-09", "ArrowRight", plain).as_deref(), Some("2026-10-10").map(|_| "2026-10-12"));
    // 从右到左时方向键反过来
    let rtl = Moving { rtl: true, ..plain };
    assert_eq!(go("2026-10-12", "ArrowRight", rtl).as_deref(), Some("2026-10-09"));
    // Home 落在周日时往周内回找
    assert_eq!(go("2026-10-14", "Home", plain).as_deref(), Some("2026-10-12"));
    assert_eq!(go("2026-10-14", "End", plain).as_deref(), Some("2026-10-16"));
    let shift = Moving { shift: true, ..plain };
    assert_eq!(go("2026-10-14", "PageDown", shift).as_deref(), Some("2027-10-14"));
    let bounded = Moving {
        end_month: Some(day("2026-10-01")),
        ..plain
    };
    // 停在边界,边界那天不可用时原地不动
    assert_eq!(go("2026-10-30", "PageDown", bounded).as_deref(), Some("2026-10-30"));
    assert_eq!(go("2026-10-14", "a", plain), None);
}

#[test]
fn a_week_of_nothing_but_unavailable_days_keeps_the_date() {
    let all = Availability {
        disabled: vec![Matcher::Weekdays(vec![0, 1, 2, 3, 4, 5, 6])],
        ..Availability::default()
    };
    assert_eq!(
        move_date(day("2026-10-14"), "ArrowDown", Moving::default(), &all),
        Some(day("2026-10-14"))
    );
}

#[test]
fn names_cover_english_ordinals_and_chinese() {
    assert_eq!(full_date_name(day("2026-10-21"), "en-US"), "Wednesday, October 21st, 2026");
    assert_eq!(full_date_name(day("2026-10-12"), "en-US"), "Monday, October 12th, 2026");
    assert_eq!(full_date_name(day("2026-10-23"), "en-US"), "Friday, October 23rd, 2026");
    assert_eq!(month_title(day("2026-10-01"), "zh-CN"), "2026年10月");
    assert_eq!(weekday_name(1, "zh-CN"), ("周一".to_owned(), "星期一".to_owned()));
    assert_eq!(week_start_of("en-US"), 0);
    assert_eq!(week_start_of("en-GB"), 1);
    assert_eq!(week_start_of("zh-CN"), 1);
}
