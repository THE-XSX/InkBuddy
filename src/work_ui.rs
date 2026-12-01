use crate::render::{
    draw_battery_icon, draw_bold_cjk, draw_bold_num, draw_centered_bold_cjk,
    draw_centered_bold_num, draw_clock_icon, draw_droplet_icon, draw_qwerty_keyboard,
    fill_circle, fill_round_rect, fit_text_size, gray_paint, hit_test_qwerty, measure_text,
    stroke_line, stroke_line_butt, truncate_text, Fonts, QwertyAction, RectF, CONTENT_W, HEIGHT,
    INK, INK_DISABLED, INK_MUTED, INK_SUB, LINE_LIGHT, MARGIN, PAPER, SURFACE, SURFACE_KEY, WIDTH,
};
use crate::weather::{read_battery_info, wmo_desc, WeatherData};
use crate::work_mode::{
    compute_work_progress, format_amount_compact, format_duration_cn, format_hm,
    format_money_delta, format_thousands_yuan, get_reminder_display_copy, FullscreenMode,
    HeroMode, KnockItem, PetKind, ReminderItem, ReminderKind, ReminderStyle, WorkModeConfig,
    WorkPhase, WorkProgress, WorkRuntime,
};
use chrono::{DateTime, Datelike, FixedOffset, Timelike};
use tiny_skia::{Color, FillRule, LineCap, LineJoin, PathBuilder, Pixmap, Stroke, Transform};

pub struct ClockWorkView<'a> {
    pub cfg: &'a WorkModeConfig,
    pub runtime: &'a WorkRuntime,
    pub now: DateTime<FixedOffset>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ClockHit {
    BackWeather,
    ToggleHeroMode,
    CycleReminder,
    ManualKnock,
    ToggleWorkMode,
    OpenSettings,
}

fn clock_footer_rect(idx: usize) -> RectF {
    let y = 950.0f32;
    let h = 52.0f32;
    match idx {
        0 => RectF::new(MARGIN, y, 210.0, h),
        1 => RectF::new(MARGIN + 224.0, y, 266.0, h),
        _ => RectF::new(WIDTH as f32 - MARGIN - 210.0, y, 210.0, h),
    }
}

fn work_topbar_rect() -> RectF {
    RectF::new(0.0, 0.0, WIDTH as f32, 58.0)
}

fn work_hero_rect() -> RectF {
    RectF::new(0.0, 58.0, WIDTH as f32, 412.0)
}

fn clock_reminder_rect() -> RectF {
    RectF::new(MARGIN, 476.0, CONTENT_W, 58.0)
}

fn clock_pet_stage_rect() -> RectF {
    RectF::new(MARGIN, 546.0, CONTENT_W, 392.0)
}

pub fn hit_test_clock(sx: u32, sy: u32, work_enabled: bool) -> ClockHit {
    let x = sx as f32;
    let y = sy as f32;

    if clock_footer_rect(0).contains(x, y) {
        return ClockHit::BackWeather;
    }
    if clock_footer_rect(1).contains(x, y) {
        return ClockHit::ToggleWorkMode;
    }
    if clock_footer_rect(2).contains(x, y) {
        return ClockHit::OpenSettings;
    }

    if work_enabled {
        if work_topbar_rect().contains(x, y) {
            return ClockHit::BackWeather;
        }
        if work_hero_rect().contains(x, y) {
            return ClockHit::ToggleHeroMode;
        }
        if clock_reminder_rect().contains(x, y) {
            return ClockHit::CycleReminder;
        }
        if clock_pet_stage_rect().contains(x, y) {
            return ClockHit::ManualKnock;
        }
    }

    ClockHit::BackWeather
}

pub(crate) fn draw_clock_footer_bar(pm: &mut Pixmap, fonts: &Fonts, work_enabled: bool) {
    let items = [
        ("返回天气", false),
        (
            if work_enabled { "牛马模式: 开" } else { "开启牛马模式" },
            work_enabled,
        ),
        ("牛马设置", false),
    ];
    for (i, &(label, active)) in items.iter().enumerate() {
        let r = clock_footer_rect(i);
        let bg = if active { INK } else { SURFACE };
        let fg = if active { PAPER } else { INK };
        fill_round_rect(pm, r.x, r.y, r.w, r.h, 12.0, Some(bg), None);
        draw_centered_bold_cjk(pm, fonts, 22.0, r.x, r.y, r.w, r.h, label, fg);
    }
}

pub fn render_work_clock_2_0(
    fonts: &Fonts,
    city: &str,
    data: Option<&WeatherData>,
    show_toast: bool,
    view: &ClockWorkView<'_>,
) -> Pixmap {
    let mut pm = Pixmap::new(WIDTH, HEIGHT).unwrap();
    pm.fill(Color::WHITE);

    let cfg = view.cfg;
    let rt = view.runtime;
    let now = view.now;
    let prog = compute_work_progress(cfg, now, rt.stats.extra_salary_earned);

    // 1. Top Compact Bar (y = 0..58)
    draw_work_topbar(&mut pm, fonts, city, data, now);

    // 2. Hero Zone (y = 58..470)
    draw_work_hero(&mut pm, fonts, cfg, rt, &prog);

    // 3. Reminder Strip (y = 476..534)
    draw_reminder_strip_2_0(&mut pm, fonts, cfg, rt, &prog);

    // 4. Big Pet & Wooden Fish Stage (y = 546..938)
    draw_pet_stage_2_0(&mut pm, fonts, cfg, rt);

    // 5. Footer 3-Button Bar (y = 950..1002)
    draw_clock_footer_bar(&mut pm, fonts, true);

    // 6. Optional 3s Toast Capsule (y = 892..938)
    if show_toast {
        let toast_txt = "轻触顶部栏返回天气 · 点主区切工资 · 点木鱼敲击";
        let toast_fsz = 19.0f32;
        let tw = measure_text(&fonts.cjk_bold, &fonts.bold, toast_fsz, toast_txt);
        let toast_w = (tw + 48.0).min(CONTENT_W);
        let toast_h = 46.0f32;
        let toast_x = (WIDTH as f32 - toast_w) * 0.5;
        let toast_y = 892.0f32;
        fill_round_rect(
            &mut pm,
            toast_x,
            toast_y,
            toast_w,
            toast_h,
            toast_h * 0.5,
            Some(INK),
            None,
        );
        draw_centered_bold_cjk(
            &mut pm,
            fonts,
            toast_fsz,
            toast_x,
            toast_y,
            toast_w,
            toast_h,
            toast_txt,
            PAPER,
        );
    }

    pm
}

fn draw_work_topbar(
    pm: &mut Pixmap,
    fonts: &Fonts,
    city: &str,
    data: Option<&WeatherData>,
    now: DateTime<FixedOffset>,
) {
    let time_str = format!("{:02}:{:02}", now.hour(), now.minute());
    draw_bold_num(pm, fonts, 26.0, MARGIN, 15.0, &time_str, INK);
    let tw = measure_text(&fonts.bold, &fonts.cjk_bold, 26.0, &time_str);

    const WK_SHORT: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
    let wk = WK_SHORT
        .get(now.weekday().num_days_from_monday() as usize)
        .copied()
        .unwrap_or("周一");
    let date_str = format!("·  {}月{}日 {}", now.month(), now.day(), wk);
    draw_bold_cjk(pm, fonts, 21.0, MARGIN + tw + 10.0, 18.0, &date_str, INK_SUB);

    let bat = read_battery_info();
    let bat_x = WIDTH as f32 - MARGIN - 34.0;
    draw_battery_icon(pm, bat_x, 20.0, bat.percent, bat.charging);

    let mut right_edge = bat_x - 8.0;
    if let Some(pct) = bat.percent {
        let pct_str = format!("{}%", pct);
        let pw = measure_text(&fonts.bold, &fonts.cjk_bold, 20.0, &pct_str);
        draw_bold_num(pm, fonts, 20.0, right_edge - pw, 18.0, &pct_str, INK);
        right_edge -= pw + 14.0;
    }

    let weather_str = if let Some(d) = data {
        format!(
            "{} · {}°C {}",
            city,
            d.current.temperature_2m.round() as i32,
            wmo_desc(d.current.weather_code)
        )
    } else {
        city.to_string()
    };
    let max_ww = (right_edge - (MARGIN + tw + 165.0)).max(120.0);
    let w_fit = truncate_text(&fonts.cjk_bold, &fonts.bold, 20.0, &weather_str, max_ww);
    let ww = measure_text(&fonts.cjk_bold, &fonts.bold, 20.0, &w_fit);
    draw_bold_cjk(pm, fonts, 20.0, right_edge - ww, 18.0, &w_fit, INK_SUB);

    stroke_line_butt(pm, 0.0, 58.0, WIDTH as f32, 58.0, LINE_LIGHT, 1.5);
}

fn draw_eink_progress_bar(
    pm: &mut Pixmap,
    fonts: &Fonts,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    progress: f32,
    fsz: f32,
) {
    fill_round_rect(pm, x, y, w, h, r, Some(SURFACE), None);
    let pct = (progress * 100.0).round().clamp(0.0, 100.0) as i32;
    let fill_w = (w * progress).clamp(0.0, w);
    if fill_w >= 4.0 {
        fill_round_rect(pm, x, y, fill_w, h, r.min(fill_w * 0.5), Some(INK), None);
    }
    fill_round_rect(pm, x, y, w, h, r, None, Some((INK, 2.0)));

    let left_txt = format!("已搬砖 {}%", pct);
    let right_txt = format!("剩余 {}%", 100 - pct);
    let left_color = if pct >= 34 { PAPER } else { INK };
    let right_color = if pct >= 82 { PAPER } else { INK_MUTED };
    let ty = y + (h - fsz) * 0.5 - fsz * 0.08;
    draw_bold_cjk(pm, fonts, fsz, x + 14.0, ty, &left_txt, left_color);
    let rw = measure_text(&fonts.cjk_bold, &fonts.bold, fsz, &right_txt);
    draw_bold_cjk(pm, fonts, fsz, x + w - 14.0 - rw, ty, &right_txt, right_color);
}

fn draw_work_hero(
    pm: &mut Pixmap,
    fonts: &Fonts,
    cfg: &WorkModeConfig,
    rt: &WorkRuntime,
    prog: &WorkProgress,
) {
    let span_str = format!("{}–{}", format_hm(cfg.start_minutes), format_hm(cfg.end_minutes));
    let rx = WIDTH as f32 - MARGIN;

    match cfg.hero_mode {
        HeroMode::Countdown => {
            // Head row (y = 74)
            let light_badge = prog.phase == WorkPhase::RestDay;
            let bw = measure_text(&fonts.cjk_bold, &fonts.bold, 19.0, &prog.badge) + 28.0;
            fill_round_rect(
                pm,
                MARGIN,
                74.0,
                bw,
                34.0,
                17.0,
                Some(if light_badge { SURFACE } else { INK }),
                if light_badge { Some((INK, 1.5)) } else { None },
            );
            draw_centered_bold_cjk(
                pm,
                fonts,
                19.0,
                MARGIN,
                74.0,
                bw,
                34.0,
                &prog.badge,
                if light_badge { INK } else { PAPER },
            );

            let meta = format!("{} · 点击切换主角 ⇄", span_str);
            let mw = measure_text(&fonts.cjk_bold, &fonts.bold, 18.0, &meta);
            draw_bold_cjk(pm, fonts, 18.0, rx - mw, 80.0, &meta, INK_MUTED);

            // Center Kicker + Giant Time/Rest
            let kw = measure_text(&fonts.cjk_bold, &fonts.bold, 23.0, &prog.kicker);
            draw_bold_cjk(pm, fonts, 23.0, (WIDTH as f32 - kw) * 0.5, 118.0, &prog.kicker, INK_SUB);

            if prog.is_time_hero {
                let sz = fit_text_size(&fonts.bold, &fonts.cjk_bold, 138.0, 96.0, &prog.hero_main, CONTENT_W - 20.0);
                let gw = measure_text(&fonts.bold, &fonts.cjk_bold, sz, &prog.hero_main);
                draw_bold_num(pm, fonts, sz, (WIDTH as f32 - gw) * 0.5, 148.0, &prog.hero_main, INK);
            } else {
                let gw = measure_text(&fonts.cjk_bold, &fonts.bold, 76.0, &prog.hero_main);
                draw_bold_cjk(pm, fonts, 76.0, (WIDTH as f32 - gw) * 0.5, 176.0, &prog.hero_main, INK);
            }

            // E-Ink Progress Bar (y = 314, h = 36)
            draw_eink_progress_bar(pm, fonts, MARGIN, 314.0, CONTENT_W, 36.0, 10.0, prog.progress, 18.0);

            // Salary Card (y = 366, h = 92)
            fill_round_rect(pm, MARGIN, 366.0, CONTENT_W, 92.0, 14.0, Some(SURFACE), Some((INK, 2.0)));
            if cfg.monthly_salary > 0.0 {
                let lbl = if prog.phase == WorkPhase::RestDay {
                    "预估日薪"
                } else {
                    "今日已赚"
                };
                let val = if prog.phase == WorkPhase::RestDay {
                    prog.daily_salary
                } else {
                    prog.earned_today
                };
                let val_str = format!("¥{:.2}", val);
                let vw = measure_text(&fonts.bold, &fonts.cjk_bold, 44.0, &val_str);
                draw_bold_num(pm, fonts, 44.0, rx - 22.0 - vw, 386.0, &val_str, INK);

                draw_bold_cjk(pm, fonts, 23.0, MARGIN + 22.0, 382.0, lbl, INK);
                let sub = format!(
                    "日薪 ¥{:.2} · 每{}秒 +¥{}",
                    prog.daily_salary,
                    cfg.knock_interval_secs,
                    format_money_delta(prog.salary_per_knock)
                );
                let sub_fit = truncate_text(&fonts.cjk_bold, &fonts.bold, 17.0, &sub, CONTENT_W - vw - 68.0);
                draw_bold_cjk(pm, fonts, 17.0, MARGIN + 22.0, 418.0, &sub_fit, INK_MUTED);
            } else {
                let val_str = format!("{} 次", rt.stats.total_knocks);
                let vw = measure_text(&fonts.bold, &fonts.cjk_bold, 42.0, &val_str);
                draw_bold_num(pm, fonts, 42.0, rx - 22.0 - vw, 386.0, &val_str, INK);
                draw_bold_cjk(pm, fonts, 23.0, MARGIN + 22.0, 382.0, "今日敲木鱼", INK);
                draw_bold_cjk(
                    pm,
                    fonts,
                    17.0,
                    MARGIN + 22.0,
                    418.0,
                    "前往「牛马设置」填写月薪解锁实时进账",
                    INK_MUTED,
                );
            }
        }
        HeroMode::Salary => {
            // Head row (y = 74)
            let badge = "实时薪资主角";
            let bw = measure_text(&fonts.cjk_bold, &fonts.bold, 19.0, badge) + 28.0;
            fill_round_rect(pm, MARGIN, 74.0, bw, 34.0, 17.0, Some(INK), None);
            draw_centered_bold_cjk(pm, fonts, 19.0, MARGIN, 74.0, bw, 34.0, badge, PAPER);

            let meta = if cfg.monthly_salary > 0.0 {
                format!("月薪 ¥{} · 点击切换主角 ⇄", format_thousands_yuan(cfg.monthly_salary))
            } else {
                "月薪未设置 · 点击切换主角 ⇄".to_string()
            };
            let mw = measure_text(&fonts.cjk_bold, &fonts.bold, 18.0, &meta);
            draw_bold_cjk(pm, fonts, 18.0, rx - mw, 80.0, &meta, INK_MUTED);

            // Center Salary Giant
            let kicker = if prog.phase == WorkPhase::RestDay {
                "预估日薪金额"
            } else {
                "今日已赚入账"
            };
            let kw = measure_text(&fonts.cjk_bold, &fonts.bold, 23.0, kicker);
            draw_bold_cjk(pm, fonts, 23.0, (WIDTH as f32 - kw) * 0.5, 124.0, kicker, INK_SUB);

            let (main_money, rate_sub) = if cfg.monthly_salary > 0.0 {
                let val = if prog.phase == WorkPhase::RestDay {
                    prog.daily_salary
                } else {
                    prog.earned_today
                };
                (
                    format!("¥{:.2}", val),
                    format!(
                        "实时流速 ¥{:.3}/秒 · 日薪目标 ¥{:.2}",
                        prog.salary_per_sec, prog.daily_salary
                    ),
                )
            } else {
                (
                    format!("{} 次", rt.stats.total_knocks),
                    "月薪未设定 · 请前往「牛马设置 → 上班与薪资」填写".to_string(),
                )
            };
            let sz = fit_text_size(&fonts.bold, &fonts.cjk_bold, 112.0, 68.0, &main_money, CONTENT_W - 24.0);
            let gw = measure_text(&fonts.bold, &fonts.cjk_bold, sz, &main_money);
            draw_bold_num(pm, fonts, sz, (WIDTH as f32 - gw) * 0.5, 162.0, &main_money, INK);

            let sw = measure_text(&fonts.cjk_bold, &fonts.bold, 20.0, &rate_sub);
            draw_bold_cjk(pm, fonts, 20.0, (WIDTH as f32 - sw) * 0.5, 304.0, &rate_sub, INK_MUTED);

            // Compact Bottom Countdown Box (y = 356, h = 100)
            fill_round_rect(pm, MARGIN, 356.0, CONTENT_W, 100.0, 14.0, Some(SURFACE), Some((INK, 2.0)));
            let span_w = measure_text(&fonts.bold, &fonts.cjk_bold, 18.0, &span_str);
            draw_bold_num(pm, fonts, 18.0, rx - 18.0 - span_w, 370.0, &span_str, INK_MUTED);
            let st_fit = truncate_text(&fonts.cjk_bold, &fonts.bold, 20.0, &prog.status_title, CONTENT_W - span_w - 54.0);
            draw_bold_cjk(pm, fonts, 20.0, MARGIN + 18.0, 368.0, &st_fit, INK);
            draw_eink_progress_bar(pm, fonts, MARGIN + 18.0, 410.0, CONTENT_W - 36.0, 30.0, 8.0, prog.progress, 15.0);
        }
    }
}

fn draw_lightning_icon(pm: &mut Pixmap, cx: f32, cy: f32, s: f32, color: u8) {
    let mut pb = PathBuilder::new();
    pb.move_to(cx + 0.08 * s, cy - 0.44 * s);
    pb.line_to(cx - 0.28 * s, cy + 0.06 * s);
    pb.line_to(cx + 0.02 * s, cy + 0.06 * s);
    pb.line_to(cx - 0.08 * s, cy + 0.44 * s);
    pb.line_to(cx + 0.28 * s, cy - 0.06 * s);
    pb.line_to(cx - 0.02 * s, cy - 0.06 * s);
    pb.close();
    if let Some(p) = pb.finish() {
        pm.fill_path(&p, &gray_paint(color), FillRule::Winding, Transform::identity(), None);
    }
}

fn draw_reminder_strip_2_0(
    pm: &mut Pixmap,
    fonts: &Fonts,
    cfg: &WorkModeConfig,
    rt: &WorkRuntime,
    prog: &WorkProgress,
) {
    let r = clock_reminder_rect();
    if cfg.reminder_style == ReminderStyle::Banner {
        if let Some(ref item) = rt.banner_reminder {
            let copy = get_reminder_display_copy(item, prog, cfg.stealth_mode);
            fill_round_rect(pm, r.x, r.y, r.w, r.h, 13.0, Some(INK), None);
            draw_reminder_icon(pm, item.kind, r.x + 28.0, r.y + r.h * 0.5, 26.0, PAPER);
            let hint = "换一条 ›";
            let hw = measure_text(&fonts.cjk_bold, &fonts.bold, 17.0, hint);
            let full_msg = format!("{} · {}", copy.title, copy.sub);
            let fit = truncate_text(&fonts.cjk_bold, &fonts.bold, 20.0, &full_msg, r.w - 64.0 - hw - 28.0);
            draw_bold_cjk(pm, fonts, 20.0, r.x + 50.0, r.y + 17.0, &fit, PAPER);
            draw_bold_cjk(pm, fonts, 17.0, r.x + r.w - hw - 18.0, r.y + 19.0, hint, SURFACE_KEY);
            return;
        }
    }

    fill_round_rect(pm, r.x, r.y, r.w, r.h, 13.0, Some(SURFACE), Some((LINE_LIGHT, 1.5)));
    fill_circle(pm, r.x + 24.0, r.y + r.h * 0.5, 5.0, Some(INK), None);

    let now_inst = std::time::Instant::now();
    let mins_left = if rt.next_reminder_at > now_inst {
        ((rt.next_reminder_at - now_inst).as_secs() + 59) / 60
    } else {
        cfg.reminder_interval_mins
    }
    .max(1);

    let enabled_names: Vec<&str> = cfg
        .reminders
        .iter()
        .filter(|it| it.enabled)
        .take(3)
        .map(|it| it.label.as_str())
        .collect();
    let names_joined = if enabled_names.is_empty() {
        "提肛/喝水".to_string()
    } else {
        enabled_names.join("/")
    };

    let (btn_lbl, has_bolt) = if cfg.reminder_style == ReminderStyle::Fullscreen {
        ("立即全屏提醒", true)
    } else {
        ("点此看一条", false)
    };
    let bw = measure_text(&fonts.cjk_bold, &fonts.bold, 18.0, btn_lbl)
        + if has_bolt { 50.0 } else { 32.0 };
    let bx = r.x + r.w - 10.0 - bw;
    let by = r.y + 9.0;
    fill_round_rect(pm, bx, by, bw, 40.0, 10.0, Some(INK), None);
    if has_bolt {
        draw_lightning_icon(pm, bx + 20.0, by + 20.0, 18.0, PAPER);
        draw_bold_cjk(pm, fonts, 18.0, bx + 33.0, by + 9.0, btn_lbl, PAPER);
    } else {
        draw_centered_bold_cjk(pm, fonts, 18.0, bx, by, bw, 40.0, btn_lbl, PAPER);
    }

    let left_txt = format!("健康提醒 · 约{}分钟后 ({})", mins_left, names_joined);
    let max_lw = (bx - 14.0) - (r.x + 38.0);
    let fit = truncate_text(&fonts.cjk_bold, &fonts.bold, 19.0, &left_txt, max_lw);
    draw_bold_cjk(pm, fonts, 19.0, r.x + 38.0, r.y + 18.0, &fit, INK_SUB);
}

fn draw_pet_stage_2_0(pm: &mut Pixmap, fonts: &Fonts, cfg: &WorkModeConfig, rt: &WorkRuntime) {
    let r = clock_pet_stage_rect();
    fill_round_rect(pm, r.x, r.y, r.w, r.h, 16.0, Some(PAPER), Some((LINE_LIGHT, 1.5)));

    // Top row (y = 560): Pet tag + interval on left, Floating bubble on right
    let tag_txt = format!("桌面宠物: {}", cfg.pet_kind.label());
    let tw = measure_text(&fonts.cjk_bold, &fonts.bold, 18.0, &tag_txt) + 24.0;
    fill_round_rect(pm, r.x + 20.0, r.y + 14.0, tw, 32.0, 7.0, Some(SURFACE), Some((LINE_LIGHT, 1.2)));
    draw_centered_bold_cjk(pm, fonts, 18.0, r.x + 20.0, r.y + 14.0, tw, 32.0, &tag_txt, INK);

    let int_txt = format!("每{}秒自动", cfg.knock_interval_secs);
    draw_bold_cjk(pm, fonts, 17.0, r.x + 20.0 + tw + 12.0, r.y + 20.0, &int_txt, INK_MUTED);

    let fish_cx = r.x + 480.0;
    let fish_cy = r.y + 216.0;
    if rt.knock_active && !rt.last_bubble.is_empty() {
        let btxt = truncate_text(&fonts.cjk_bold, &fonts.bold, 22.0, &rt.last_bubble, 250.0);
        let btw = measure_text(&fonts.cjk_bold, &fonts.bold, 22.0, &btxt);
        let bw = (btw + 44.0).max(132.0);
        let bh = 44.0f32;
        let bx = (fish_cx - bw * 0.5).clamp(r.x + 340.0, r.x + r.w - bw - 22.0);
        let by = r.y + 14.0;
        fill_round_rect(pm, bx, by, bw, bh, 22.0, Some(INK), None);
        draw_centered_bold_cjk(pm, fonts, 22.0, bx, by, bw, bh, &btxt, PAPER);
        fill_circle(pm, bx + bw * 0.5, by + bh + 10.0, 4.5, Some(INK), None);
    } else {
        let hint = if rt.last_bubble.is_empty() {
            "轻触敲木鱼...".to_string()
        } else {
            format!("刚刚: {}", rt.last_bubble)
        };
        let fit = truncate_text(&fonts.cjk_bold, &fonts.bold, 18.0, &hint, 240.0);
        let hw = measure_text(&fonts.cjk_bold, &fonts.bold, 18.0, &fit);
        let bw = (hw + 32.0).max(132.0);
        let bh = 36.0f32;
        let bx = (fish_cx - bw * 0.5).clamp(r.x + 340.0, r.x + r.w - bw - 22.0);
        let by = r.y + 16.0;
        fill_round_rect(pm, bx, by, bw, bh, 18.0, Some(SURFACE), Some((LINE_LIGHT, 1.2)));
        draw_centered_bold_cjk(pm, fonts, 18.0, bx, by, bw, bh, &fit, INK_SUB);
    }

    // Center Big Pet + Wooden Fish + Mallet
    fill_round_rect(pm, r.x + 90.0, r.y + 278.0, 534.0, 18.0, 9.0, Some(SURFACE), None);
    let pet_cx = r.x + 210.0;
    let pet_cy = r.y + 194.0;
    draw_desktop_pet_big(pm, cfg.pet_kind, pet_cx, pet_cy, rt.knock_active);
    draw_wooden_fish_big(pm, fish_cx, fish_cy, rt.knock_active);
    draw_mallet_big(
        pm,
        pet_cx + 56.0,
        pet_cy + 22.0,
        fish_cx - 10.0,
        fish_cy - 52.0,
        rt.knock_active,
    );

    // Bottom Ledger Strip (y = r.y + 332 .. r.y + r.h)
    let leg_y = r.y + 334.0;
    stroke_line_butt(pm, r.x + 20.0, leg_y, r.x + r.w - 20.0, leg_y, LINE_LIGHT, 1.2);

    let count_txt = format!("点木鱼+1 · 共{}次", rt.stats.total_knocks);
    let cw = measure_text(&fonts.cjk_bold, &fonts.bold, 17.0, &count_txt);
    draw_bold_cjk(pm, fonts, 17.0, r.x + r.w - 20.0 - cw, leg_y + 18.0, &count_txt, INK_MUTED);

    let max_pills_right = r.x + r.w - 20.0 - cw - 12.0;
    let mut px = r.x + 20.0;
    let mut shown = 0usize;
    for item in cfg.knock_items.iter().filter(|it| it.enabled && !it.is_salary) {
        if shown >= 4 {
            break;
        }
        let tot = rt.stats.total_for(&item.label);
        let pill_txt = format!("{} +{}", item.label, format_amount_compact(tot));
        let pw = measure_text(&fonts.cjk_bold, &fonts.bold, 18.0, &pill_txt) + 24.0;
        if px + pw > max_pills_right {
            break;
        }
        fill_round_rect(pm, px, leg_y + 12.0, pw, 34.0, 17.0, Some(SURFACE), None);
        draw_centered_bold_cjk(pm, fonts, 18.0, px, leg_y + 12.0, pw, 34.0, &pill_txt, INK);
        px += pw + 10.0;
        shown += 1;
    }
    if shown == 0 {
        draw_bold_cjk(
            pm,
            fonts,
            17.0,
            r.x + 20.0,
            leg_y + 18.0,
            "可在设置中启用更多木鱼文案",
            INK_MUTED,
        );
    }
}

fn draw_wooden_fish_big(pm: &mut Pixmap, cx: f32, cy: f32, knock: bool) {
    let dy = if knock { 3.0 } else { 0.0 };
    let y = cy + dy;

    // Cushion
    fill_round_rect(
        pm,
        cx - 70.0,
        cy + 30.0,
        140.0,
        22.0,
        11.0,
        Some(SURFACE_KEY),
        Some((INK, 3.2)),
    );

    // Fish body
    let mut pb = PathBuilder::new();
    pb.move_to(cx - 58.0, y + 6.0);
    pb.cubic_to(cx - 58.0, y - 42.0, cx - 16.0, y - 48.0, cx + 12.0, y - 45.0);
    pb.cubic_to(cx + 48.0, y - 40.0, cx + 62.0, y - 14.0, cx + 58.0, y + 14.0);
    pb.cubic_to(cx + 52.0, y + 34.0, cx + 16.0, y + 34.0, cx - 24.0, y + 34.0);
    pb.cubic_to(cx - 48.0, y + 34.0, cx - 58.0, y + 22.0, cx - 58.0, y + 6.0);
    pb.close();
    if let Some(p) = pb.finish() {
        pm.fill_path(&p, &gray_paint(SURFACE), FillRule::Winding, Transform::identity(), None);
        let st = Stroke {
            width: 4.2,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pm.stroke_path(&p, &gray_paint(INK), &st, Transform::identity(), None);
    }

    // Mouth slit & hole
    stroke_line(pm, cx - 46.0, y + 3.0, cx + 12.0, y + 3.0, INK, 4.8);
    fill_circle(pm, cx + 18.0, y + 3.0, 8.0, Some(INK), None);

    // Wood grain curve
    let mut gpb = PathBuilder::new();
    gpb.move_to(cx - 34.0, y - 20.0);
    gpb.quad_to(cx, y - 32.0, cx + 30.0, y - 18.0);
    if let Some(gp) = gpb.finish() {
        let st = Stroke {
            width: 2.8,
            line_cap: LineCap::Round,
            ..Stroke::default()
        };
        pm.stroke_path(&gp, &gray_paint(INK_MUTED), &st, Transform::identity(), None);
    }

    if knock {
        for (x0, y0, x1, y1) in [
            (cx - 26.0, y - 58.0, cx - 52.0, y - 80.0),
            (cx - 4.0, y - 64.0, cx - 4.0, y - 90.0),
            (cx + 22.0, y - 58.0, cx + 48.0, y - 80.0),
        ] {
            stroke_line(pm, x0, y0, x1, y1, INK, 3.8);
        }
    }
}

fn draw_mallet_big(
    pm: &mut Pixmap,
    hand_x: f32,
    hand_y: f32,
    fish_hit_x: f32,
    fish_hit_y: f32,
    knock: bool,
) {
    let (hx, hy) = if knock {
        (fish_hit_x, fish_hit_y)
    } else {
        (fish_hit_x - 26.0, fish_hit_y - 50.0)
    };
    stroke_line(pm, hand_x, hand_y, hx, hy, INK, 5.5);
    fill_circle(pm, hx, hy, 12.5, Some(INK), None);
    fill_circle(pm, hx - 3.0, hy - 3.0, 3.4, Some(PAPER), None);
}

fn draw_desktop_pet_big(pm: &mut Pixmap, kind: PetKind, cx: f32, cy: f32, knock: bool) {
    let bob = if knock { 4.0 } else { 0.0 };
    let y = cy + bob;

    match kind {
        PetKind::Ox => {
            // Tail
            let mut tpb = PathBuilder::new();
            tpb.move_to(cx - 44.0, y + 46.0);
            tpb.quad_to(cx - 76.0, y + 30.0, cx - 68.0, y + 8.0);
            if let Some(tp) = tpb.finish() {
                let st = Stroke {
                    width: 3.8,
                    line_cap: LineCap::Round,
                    ..Stroke::default()
                };
                pm.stroke_path(&tp, &gray_paint(INK), &st, Transform::identity(), None);
            }
            fill_circle(pm, cx - 68.0, y + 6.0, 6.0, Some(INK), None);

            // Body
            fill_round_rect(pm, cx - 46.0, y + 10.0, 92.0, 66.0, 30.0, Some(PAPER), Some((INK, 4.2)));
            // Tie knot + blade
            let mut tie = PathBuilder::new();
            tie.move_to(cx, y + 22.0);
            tie.line_to(cx - 9.0, y + 48.0);
            tie.line_to(cx, y + 62.0);
            tie.line_to(cx + 9.0, y + 48.0);
            tie.close();
            if let Some(tp) = tie.finish() {
                pm.fill_path(&tp, &gray_paint(INK), FillRule::Winding, Transform::identity(), None);
            }
            fill_round_rect(pm, cx - 6.0, y + 16.0, 12.0, 8.0, 3.0, Some(INK), None);
            // Hooves
            fill_round_rect(pm, cx - 35.0, y + 62.0, 22.0, 16.0, 6.0, Some(INK), None);
            fill_round_rect(pm, cx + 13.0, y + 62.0, 22.0, 16.0, 6.0, Some(INK), None);
            // Right arm holding mallet
            fill_round_rect(pm, cx + 32.0, y + 16.0, 28.0, 16.0, 8.0, Some(PAPER), Some((INK, 3.8)));

            // Ears
            fill_round_rect(pm, cx - 70.0, y - 46.0, 25.0, 16.0, 8.0, Some(SURFACE), Some((INK, 3.8)));
            fill_round_rect(pm, cx + 45.0, y - 46.0, 25.0, 16.0, 8.0, Some(SURFACE), Some((INK, 3.8)));

            // Horns
            for side in [-1.0f32, 1.0f32] {
                let mut hp = PathBuilder::new();
                hp.move_to(cx + side * 36.0, y - 56.0);
                hp.quad_to(cx + side * 54.0, y - 88.0, cx + side * 26.0, y - 90.0);
                hp.quad_to(cx + side * 32.0, y - 73.0, cx + side * 18.0, y - 62.0);
                hp.close();
                if let Some(p) = hp.finish() {
                    pm.fill_path(&p, &gray_paint(SURFACE_KEY), FillRule::Winding, Transform::identity(), None);
                    let st = Stroke { width: 3.8, line_join: LineJoin::Round, ..Stroke::default() };
                    pm.stroke_path(&p, &gray_paint(INK), &st, Transform::identity(), None);
                }
            }

            // Head
            fill_round_rect(pm, cx - 52.0, y - 66.0, 104.0, 88.0, 38.0, Some(PAPER), Some((INK, 4.2)));
            // Snout
            fill_round_rect(pm, cx - 34.0, y - 14.0, 68.0, 32.0, 16.0, Some(SURFACE), Some((INK, 3.2)));
            fill_circle(pm, cx - 14.0, y + 2.0, 4.0, Some(INK), None);
            fill_circle(pm, cx + 14.0, y + 2.0, 4.0, Some(INK), None);

            draw_pet_eyes_big(pm, cx, y - 33.0, knock);
        }
        PetKind::Cat => {
            // Tail
            let mut tpb = PathBuilder::new();
            tpb.move_to(cx - 42.0, y + 54.0);
            tpb.cubic_to(cx - 78.0, y + 48.0, cx - 76.0, y + 4.0, cx - 56.0, y + 10.0);
            if let Some(tp) = tpb.finish() {
                let st = Stroke { width: 6.2, line_cap: LineCap::Round, ..Stroke::default() };
                pm.stroke_path(&tp, &gray_paint(INK), &st, Transform::identity(), None);
            }
            // Body
            fill_round_rect(pm, cx - 44.0, y + 10.0, 88.0, 66.0, 30.0, Some(PAPER), Some((INK, 4.2)));
            // Bell collar
            stroke_line(pm, cx - 30.0, y + 18.0, cx + 30.0, y + 18.0, INK, 4.2);
            fill_circle(pm, cx, y + 27.0, 8.5, Some(SURFACE_KEY), Some((INK, 3.0)));
            // Arm
            fill_round_rect(pm, cx + 30.0, y + 16.0, 28.0, 16.0, 8.0, Some(PAPER), Some((INK, 3.8)));
            // Ears
            for side in [-1.0f32, 1.0f32] {
                let mut ep = PathBuilder::new();
                ep.move_to(cx + side * 16.0, y - 62.0);
                ep.line_to(cx + side * 46.0, y - 90.0);
                ep.line_to(cx + side * 48.0, y - 40.0);
                ep.close();
                if let Some(p) = ep.finish() {
                    pm.fill_path(&p, &gray_paint(PAPER), FillRule::Winding, Transform::identity(), None);
                    let st = Stroke { width: 4.2, line_join: LineJoin::Round, ..Stroke::default() };
                    pm.stroke_path(&p, &gray_paint(INK), &st, Transform::identity(), None);
                }
            }
            // Head
            fill_round_rect(pm, cx - 52.0, y - 66.0, 104.0, 84.0, 38.0, Some(PAPER), Some((INK, 4.2)));
            // Whiskers
            stroke_line(pm, cx - 60.0, y - 20.0, cx - 36.0, y - 16.0, INK, 2.6);
            stroke_line(pm, cx - 60.0, y - 8.0, cx - 36.0, y - 8.0, INK, 2.6);
            stroke_line(pm, cx + 36.0, y - 16.0, cx + 60.0, y - 20.0, INK, 2.6);
            stroke_line(pm, cx + 36.0, y - 8.0, cx + 60.0, y - 8.0, INK, 2.6);
            // Mouth
            fill_circle(pm, cx, y - 14.0, 3.5, Some(INK), None);
            stroke_line(pm, cx - 9.0, y - 5.0, cx, y - 10.0, INK, 3.0);
            stroke_line(pm, cx, y - 10.0, cx + 9.0, y - 5.0, INK, 3.0);

            draw_pet_eyes_big(pm, cx, y - 30.0, knock);
        }
        PetKind::Capybara => {
            // Body
            fill_round_rect(pm, cx - 50.0, y + 8.0, 100.0, 68.0, 30.0, Some(SURFACE), Some((INK, 4.2)));
            // Arm
            fill_round_rect(pm, cx + 32.0, y + 16.0, 28.0, 16.0, 8.0, Some(SURFACE), Some((INK, 3.8)));
            // Ears
            fill_circle(pm, cx - 38.0, y - 60.0, 12.0, Some(SURFACE_KEY), Some((INK, 3.8)));
            fill_circle(pm, cx + 38.0, y - 60.0, 12.0, Some(SURFACE_KEY), Some((INK, 3.8)));
            // Head
            fill_round_rect(pm, cx - 54.0, y - 62.0, 108.0, 84.0, 32.0, Some(SURFACE), Some((INK, 4.2)));
            // Tangerine on head
            fill_circle(pm, cx, y - 76.0, 15.0, Some(PAPER), Some((INK, 3.5)));
            stroke_line(pm, cx, y - 91.0, cx + 7.0, y - 98.0, INK, 3.2);
            // Snout
            fill_round_rect(pm, cx - 24.0, y - 18.0, 48.0, 30.0, 14.0, Some(PAPER), Some((INK, 3.0)));
            fill_circle(pm, cx - 9.0, y - 6.0, 3.2, Some(INK), None);
            fill_circle(pm, cx + 9.0, y - 6.0, 3.2, Some(INK), None);
            stroke_line(pm, cx, y - 2.0, cx, y + 7.0, INK, 2.8);

            if knock {
                draw_pet_eyes_big(pm, cx, y - 36.0, true);
            } else {
                stroke_line(pm, cx - 30.0, y - 36.0, cx - 14.0, y - 36.0, INK, 4.0);
                stroke_line(pm, cx + 14.0, y - 36.0, cx + 30.0, y - 36.0, INK, 4.0);
            }
        }
    }
}

fn draw_pet_eyes_big(pm: &mut Pixmap, cx: f32, ey: f32, knock: bool) {
    if knock {
        for side in [-1.0f32, 1.0f32] {
            let ex = cx + side * 20.0;
            stroke_line(pm, ex - 8.0, ey + 3.0, ex, ey - 5.0, INK, 4.0);
            stroke_line(pm, ex, ey - 5.0, ex + 8.0, ey + 3.0, INK, 4.0);
        }
    } else {
        for side in [-1.0f32, 1.0f32] {
            let ex = cx + side * 20.0;
            fill_circle(pm, ex, ey, 6.0, Some(INK), None);
            fill_circle(pm, ex - 2.0, ey - 2.0, 2.0, Some(PAPER), None);
        }
    }
}

fn draw_reminder_icon(pm: &mut Pixmap, kind: ReminderKind, cx: f32, cy: f32, s: f32, color: u8) {
    let sw = if s > 40.0 { 5.0 } else { 2.4 };
    match kind {
        ReminderKind::Water => {
            if s <= 40.0 {
                draw_droplet_icon(pm, cx, cy, s, color);
            } else {
                let mut pb = PathBuilder::new();
                pb.move_to(cx, cy - 0.36 * s);
                pb.cubic_to(
                    cx + 0.24 * s,
                    cy - 0.08 * s,
                    cx + 0.30 * s,
                    cy + 0.36 * s,
                    cx,
                    cy + 0.36 * s,
                );
                pb.cubic_to(
                    cx - 0.30 * s,
                    cy + 0.36 * s,
                    cx - 0.24 * s,
                    cy - 0.08 * s,
                    cx,
                    cy - 0.36 * s,
                );
                pb.close();
                if let Some(p) = pb.finish() {
                    let st = Stroke {
                        width: sw,
                        line_join: LineJoin::Round,
                        ..Stroke::default()
                    };
                    pm.stroke_path(&p, &gray_paint(color), &st, Transform::identity(), None);
                }
            }
        }
        ReminderKind::Countdown => draw_clock_icon(pm, cx, cy, s, color, sw),
        ReminderKind::Walk => {
            fill_circle(pm, cx, cy - 0.30 * s, 0.11 * s, Some(color), None);
            stroke_line(pm, cx, cy - 0.16 * s, cx - 0.04 * s, cy + 0.10 * s, color, sw);
            stroke_line(pm, cx - 0.04 * s, cy + 0.10 * s, cx - 0.22 * s, cy + 0.38 * s, color, sw);
            stroke_line(pm, cx - 0.04 * s, cy + 0.10 * s, cx + 0.20 * s, cy + 0.36 * s, color, sw);
            stroke_line(pm, cx - 0.22 * s, cy - 0.02 * s, cx + 0.20 * s, cy + 0.02 * s, color, sw);
        }
        ReminderKind::Kegel => {
            stroke_line(pm, cx - 0.26 * s, cy + 0.18 * s, cx, cy - 0.08 * s, color, sw);
            stroke_line(pm, cx, cy - 0.08 * s, cx + 0.26 * s, cy + 0.18 * s, color, sw);
            stroke_line(pm, cx - 0.20 * s, cy - 0.06 * s, cx, cy - 0.32 * s, color, sw);
            stroke_line(pm, cx, cy - 0.32 * s, cx + 0.20 * s, cy - 0.06 * s, color, sw);
            if s > 40.0 {
                stroke_line(pm, cx - 0.24 * s, cy + 0.34 * s, cx + 0.24 * s, cy + 0.34 * s, color, sw);
            }
        }
        ReminderKind::Eyes => {
            let mut pb = PathBuilder::new();
            pb.move_to(cx - 0.42 * s, cy);
            pb.quad_to(cx, cy - 0.34 * s, cx + 0.42 * s, cy);
            pb.quad_to(cx, cy + 0.34 * s, cx - 0.42 * s, cy);
            pb.close();
            if let Some(p) = pb.finish() {
                let st = Stroke {
                    width: sw,
                    ..Stroke::default()
                };
                pm.stroke_path(&p, &gray_paint(color), &st, Transform::identity(), None);
            }
            fill_circle(pm, cx, cy, 0.12 * s, Some(color), None);
        }
        ReminderKind::Custom => {
            stroke_line(pm, cx, cy - 0.36 * s, cx, cy + 0.36 * s, color, sw);
            stroke_line(pm, cx - 0.36 * s, cy, cx + 0.36 * s, cy, color, sw);
            stroke_line(pm, cx - 0.22 * s, cy - 0.22 * s, cx + 0.22 * s, cy + 0.22 * s, color, sw * 0.8);
            stroke_line(pm, cx + 0.22 * s, cy - 0.22 * s, cx - 0.22 * s, cy + 0.22 * s, color, sw * 0.8);
        }
    }
}

// =========================================================================
// Page 3B: Fullscreen Inverted Reminder & Off-Work Celebration (Black BG)
// =========================================================================

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum FullscreenHit {
    DoneOrBack,
    NextReminder,
    ToggleStealth,
    TapKegelDots,
}

fn fs_cta_rect(is_offwork: bool) -> RectF {
    if is_offwork {
        RectF::new(30.0, 908.0, WIDTH as f32 - 60.0, 82.0)
    } else {
        RectF::new(30.0, 804.0, WIDTH as f32 - 60.0, 82.0)
    }
}

fn fs_next_btn_rect() -> RectF {
    RectF::new(136.0, 912.0, 224.0, 50.0)
}

fn fs_stealth_btn_rect() -> RectF {
    RectF::new(382.0, 912.0, 240.0, 50.0)
}

fn fs_kegel_dots_rect() -> RectF {
    RectF::new(146.0, 618.0, 466.0, 62.0)
}

pub fn hit_test_fullscreen_reminder(
    sx: u32,
    sy: u32,
    mode: FullscreenMode,
    has_dots: bool,
) -> Option<FullscreenHit> {
    let x = sx as f32;
    let y = sy as f32;
    let is_offwork = mode == FullscreenMode::OffWork;

    if fs_cta_rect(is_offwork).contains(x, y) {
        return Some(FullscreenHit::DoneOrBack);
    }
    if !is_offwork {
        if has_dots && fs_kegel_dots_rect().contains(x, y) {
            return Some(FullscreenHit::TapKegelDots);
        }
        if fs_next_btn_rect().contains(x, y) {
            return Some(FullscreenHit::NextReminder);
        }
        if fs_stealth_btn_rect().contains(x, y) {
            return Some(FullscreenHit::ToggleStealth);
        }
    }
    None
}

pub fn render_fullscreen_reminder(
    fonts: &Fonts,
    cfg: &WorkModeConfig,
    rt: &WorkRuntime,
    now: DateTime<FixedOffset>,
) -> Pixmap {
    let mut pm = Pixmap::new(WIDTH, HEIGHT).unwrap();
    pm.fill(Color::BLACK);

    let prog = compute_work_progress(cfg, now, rt.stats.extra_salary_earned);

    if rt.fullscreen_mode == FullscreenMode::OffWork {
        // Topbar
        let top_l = format!("{} · 准点下班打卡", format_hm(cfg.end_minutes));
        draw_bold_cjk(&mut pm, fonts, 22.0, 30.0, 28.0, &top_l, PAPER);
        let badge = "搬砖进度 100%";
        let bw = measure_text(&fonts.cjk_bold, &fonts.bold, 18.0, badge) + 32.0;
        fill_round_rect(&mut pm, WIDTH as f32 - 30.0 - bw, 22.0, bw, 36.0, 18.0, None, Some((PAPER, 2.0)));
        draw_centered_bold_cjk(&mut pm, fonts, 18.0, WIDTH as f32 - 30.0 - bw, 22.0, bw, 36.0, badge, PAPER);
        stroke_line_butt(&mut pm, 30.0, 74.0, WIDTH as f32 - 30.0, 74.0, 56, 1.5);

        // Celebrating Cow throwing tie
        draw_offwork_cow(&mut pm, WIDTH as f32 * 0.5, 250.0);

        // Title & Subtitle
        let title = "今日搬砖结束，快跑！";
        let tsz = fit_text_size(&fonts.cjk_bold, &fonts.bold, 58.0, 42.0, title, WIDTH as f32 - 60.0);
        let tw = measure_text(&fonts.cjk_bold, &fonts.bold, tsz, title);
        draw_bold_cjk(&mut pm, fonts, tsz, (WIDTH as f32 - tw) * 0.5, 420.0, title, PAPER);

        let sub = "关掉电脑，把烦恼留在工位，今晚的时间属于你自己";
        let ssz = fit_text_size(&fonts.cjk_bold, &fonts.bold, 24.0, 18.0, sub, WIDTH as f32 - 70.0);
        let sw = measure_text(&fonts.cjk_bold, &fonts.bold, ssz, sub);
        draw_bold_cjk(&mut pm, fonts, ssz, (WIDTH as f32 - sw) * 0.5, 504.0, sub, 224);

        // 3-Column Stats Box
        let bx = 30.0f32;
        let by = 590.0f32;
        let bw_box = WIDTH as f32 - 60.0;
        let bh_box = 132.0f32;
        fill_round_rect(&mut pm, bx, by, bw_box, bh_box, 18.0, None, Some((PAPER, 2.5)));
        let col_w = bw_box / 3.0;
        stroke_line_butt(&mut pm, bx + col_w, by + 12.0, bx + col_w, by + bh_box - 12.0, 72, 1.5);
        stroke_line_butt(&mut pm, bx + 2.0 * col_w, by + 12.0, bx + 2.0 * col_w, by + bh_box - 12.0, 72, 1.5);

        let earned_str = if cfg.monthly_salary > 0.0 {
            format!("¥{:.2}", prog.daily_salary + rt.stats.extra_salary_earned)
        } else {
            "无价".to_string()
        };
        let cols = [
            ("今日入账", earned_str),
            ("累计敲木鱼", format!("{} 次", rt.stats.total_knocks)),
            ("健康打卡", format!("{} 次", rt.stats.health_checkins)),
        ];
        for (i, (lbl, val)) in cols.iter().enumerate() {
            let cx = bx + (i as f32) * col_w;
            draw_centered_bold_cjk(&mut pm, fonts, 19.0, cx, by + 20.0, col_w, 28.0, lbl, 204);
            let vsz = fit_text_size(&fonts.bold, &fonts.cjk_bold, 34.0, 22.0, val, col_w - 20.0);
            draw_centered_bold_num(&mut pm, fonts, vsz, cx, by + 62.0, col_w, 46.0, val, PAPER);
        }

        let cta = fs_cta_rect(true);
        fill_round_rect(&mut pm, cta.x, cta.y, cta.w, cta.h, 16.0, Some(PAPER), None);
        draw_centered_bold_cjk(&mut pm, fonts, 28.0, cta.x, cta.y, cta.w, cta.h, "明天再战，返回主屏", INK);
        return pm;
    }

    // Health Reminder Variant
    let fallback = ReminderItem {
        kind: ReminderKind::Kegel,
        label: "提肛".to_string(),
        text: String::new(),
        enabled: true,
    };
    let item = rt
        .active_reminder
        .as_ref()
        .or_else(|| cfg.reminders.first())
        .unwrap_or(&fallback);
    let copy = get_reminder_display_copy(item, &prog, cfg.stealth_mode);

    let top_l = format!("定时健康提醒 · {:02}:{:02}", now.hour(), now.minute());
    draw_bold_cjk(&mut pm, fonts, 21.0, 30.0, 28.0, &top_l, PAPER);
    let timer_badge = if cfg.must_confirm_reminder {
        "必须打卡关闭".to_string()
    } else {
        format!("{}s 后自动返回", rt.rem_countdown_sec)
    };
    let tbw = measure_text(&fonts.cjk_bold, &fonts.bold, 18.0, &timer_badge) + 32.0;
    fill_round_rect(&mut pm, WIDTH as f32 - 30.0 - tbw, 22.0, tbw, 36.0, 18.0, None, Some((140, 1.8)));
    draw_centered_bold_cjk(
        &mut pm,
        fonts,
        18.0,
        WIDTH as f32 - 30.0 - tbw,
        22.0,
        tbw,
        36.0,
        &timer_badge,
        PAPER,
    );
    stroke_line_butt(&mut pm, 30.0, 74.0, WIDTH as f32 - 30.0, 74.0, 56, 1.5);

    // Big white circle + icon
    fill_circle(&mut pm, WIDTH as f32 * 0.5, 226.0, 88.0, None, Some((PAPER, 4.0)));
    draw_reminder_icon(&mut pm, item.kind, WIDTH as f32 * 0.5, 226.0, 96.0, PAPER);

    // Title
    let tsz = fit_text_size(&fonts.cjk_bold, &fonts.bold, 64.0, 40.0, &copy.title, WIDTH as f32 - 64.0);
    let tw = measure_text(&fonts.cjk_bold, &fonts.bold, tsz, &copy.title);
    draw_bold_cjk(&mut pm, fonts, tsz, (WIDTH as f32 - tw) * 0.5, 360.0, &copy.title, PAPER);

    // Subtitle
    let ssz = fit_text_size(&fonts.cjk_bold, &fonts.bold, 26.0, 19.0, &copy.sub, WIDTH as f32 - 80.0);
    let sw = measure_text(&fonts.cjk_bold, &fonts.bold, ssz, &copy.sub);
    draw_bold_cjk(&mut pm, fonts, ssz, (WIDTH as f32 - sw) * 0.5, 456.0, &copy.sub, 224);

    // 10-dot Kegel tracker
    if copy.has_dots {
        let dr = fs_kegel_dots_rect();
        fill_round_rect(&mut pm, dr.x, dr.y, dr.w, dr.h, 31.0, None, Some((80, 1.8)));
        let step = 42.0f32;
        let x0 = dr.x + (dr.w - 9.0 * step) * 0.5;
        let cy = dr.y + dr.h * 0.5;
        for i in 0..10u8 {
            let cx = x0 + (i as f32) * step;
            if i < rt.kegel_reps {
                fill_circle(&mut pm, cx, cy, 13.0, Some(PAPER), None);
            } else {
                fill_circle(&mut pm, cx, cy, 13.0, None, Some((PAPER, 3.0)));
            }
        }
        let rep_msg = if rt.kegel_reps >= 10 {
            "已完成 10 / 10 次！点击下方按钮收工".to_string()
        } else {
            format!("轻点圆点记录次数（已完成 {} / 10 次）", rt.kegel_reps)
        };
        let rw = measure_text(&fonts.cjk_bold, &fonts.bold, 19.0, &rep_msg);
        draw_bold_cjk(&mut pm, fonts, 19.0, (WIDTH as f32 - rw) * 0.5, 696.0, &rep_msg, 204);
    }

    let cta = fs_cta_rect(false);
    fill_round_rect(&mut pm, cta.x, cta.y, cta.w, cta.h, 16.0, Some(PAPER), None);
    draw_centered_bold_cjk(
        &mut pm,
        fonts,
        28.0,
        cta.x,
        cta.y,
        cta.w,
        cta.h,
        "已完成，返回主屏（健康 +10）",
        INK,
    );

    let nb = fs_next_btn_rect();
    fill_round_rect(&mut pm, nb.x, nb.y, nb.w, nb.h, 25.0, None, Some((120, 1.8)));
    draw_centered_bold_cjk(&mut pm, fonts, 20.0, nb.x, nb.y, nb.w, nb.h, "换一条提醒", PAPER);

    let sb = fs_stealth_btn_rect();
    fill_round_rect(&mut pm, sb.x, sb.y, sb.w, sb.h, 25.0, None, Some((120, 1.8)));
    let stxt = if cfg.stealth_mode {
        "暗语防社死: 开"
    } else {
        "切换暗语防社死"
    };
    draw_centered_bold_cjk(&mut pm, fonts, 20.0, sb.x, sb.y, sb.w, sb.h, stxt, PAPER);

    pm
}

fn draw_offwork_cow(pm: &mut Pixmap, cx: f32, cy: f32) {
    // Celebration sparkles
    stroke_line(pm, cx - 122.0, cy - 60.0, cx - 108.0, cy - 46.0, PAPER, 4.0);
    stroke_line(pm, cx - 108.0, cy - 60.0, cx - 122.0, cy - 46.0, PAPER, 4.0);
    stroke_line(pm, cx + 118.0, cy - 68.0, cx + 132.0, cy - 54.0, PAPER, 4.0);
    stroke_line(pm, cx + 132.0, cy - 68.0, cx + 118.0, cy - 54.0, PAPER, 4.0);
    fill_circle(pm, cx - 84.0, cy - 86.0, 5.0, Some(PAPER), None);
    fill_circle(pm, cx + 100.0, cy - 8.0, 5.0, Some(PAPER), None);

    // Tossed flying tie on upper-right
    let tx = cx + 78.0;
    let ty = cy - 66.0;
    let mut tie = PathBuilder::new();
    tie.move_to(tx, ty);
    tie.line_to(tx + 18.0, ty - 14.0);
    tie.line_to(tx + 46.0, ty - 34.0);
    tie.line_to(tx + 28.0, ty - 4.0);
    tie.close();
    if let Some(p) = tie.finish() {
        pm.fill_path(&p, &gray_paint(PAPER), FillRule::Winding, Transform::identity(), None);
    }

    // Body + arms + legs (white strokes on black)
    fill_round_rect(pm, cx - 42.0, cy + 10.0, 84.0, 62.0, 26.0, Some(INK), Some((PAPER, 4.5)));
    stroke_line(pm, cx - 42.0, cy + 28.0, cx - 72.0, cy - 12.0, PAPER, 5.0);
    stroke_line(pm, cx + 42.0, cy + 28.0, cx + 68.0, cy - 18.0, PAPER, 5.0);
    stroke_line(pm, cx - 22.0, cy + 70.0, cx - 40.0, cy + 90.0, PAPER, 5.5);
    stroke_line(pm, cx + 22.0, cy + 70.0, cx + 44.0, cy + 88.0, PAPER, 5.5);

    // Horns & ears
    for side in [-1.0f32, 1.0f32] {
        let mut hp = PathBuilder::new();
        hp.move_to(cx + side * 32.0, cy - 52.0);
        hp.quad_to(cx + side * 46.0, cy - 84.0, cx + side * 20.0, cy - 78.0);
        if let Some(p) = hp.finish() {
            let st = Stroke { width: 4.5, line_cap: LineCap::Round, ..Stroke::default() };
            pm.stroke_path(&p, &gray_paint(PAPER), &st, Transform::identity(), None);
        }
        fill_round_rect(pm, cx + side * 50.0 - 12.0, cy - 42.0, 24.0, 14.0, 7.0, Some(INK), Some((PAPER, 4.0)));
    }

    // Head
    fill_round_rect(pm, cx - 48.0, cy - 64.0, 96.0, 82.0, 34.0, Some(INK), Some((PAPER, 4.8)));
    // Happy ^ ^ eyes
    for side in [-1.0f32, 1.0f32] {
        let ex = cx + side * 20.0;
        stroke_line(pm, ex - 9.0, cy - 28.0, ex, cy - 37.0, PAPER, 4.2);
        stroke_line(pm, ex, cy - 37.0, ex + 9.0, cy - 28.0, PAPER, 4.2);
    }
    // Snout
    fill_round_rect(pm, cx - 32.0, cy - 18.0, 64.0, 30.0, 14.0, Some(INK), Some((PAPER, 4.2)));
    fill_circle(pm, cx - 14.0, cy - 3.0, 3.8, Some(PAPER), None);
    fill_circle(pm, cx + 14.0, cy - 3.0, 3.8, Some(PAPER), None);
}

// =========================================================================
// Page 4: Work Mode Settings Screen (3 Tabs)
// =========================================================================

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SettingsTab {
    Schedule,
    PetAndText,
    Reminders,
}

#[derive(Clone)]
pub struct WorkSettingsState {
    pub tab: SettingsTab,
    pub cfg: WorkModeConfig,
    pub salary_input: String,
    pub custom_knock_input: String,
    pub custom_rem_input: String,
    pub knock_page: usize,
    pub rem_page: usize,
    pub status_msg: String,
}

impl WorkSettingsState {
    pub fn from_config(cfg: &WorkModeConfig) -> Self {
        let sal = if cfg.monthly_salary > 0.0 {
            format!("{}", cfg.monthly_salary.round() as u64)
        } else {
            String::new()
        };
        Self {
            tab: SettingsTab::Schedule,
            cfg: cfg.clone(),
            salary_input: sal,
            custom_knock_input: String::new(),
            custom_rem_input: String::new(),
            knock_page: 0,
            rem_page: 0,
            status_msg: String::new(),
        }
    }

    pub fn sync_salary_from_input(&mut self) {
        self.cfg.monthly_salary = self.salary_input.parse::<f64>().unwrap_or(0.0);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkSettingsHit {
    SaveAndExit,
    SwitchTab(SettingsTab),
    ToggleEnabled,
    AdjustStart(i16),
    AdjustEnd(i16),
    ToggleWeekday(usize),
    SalaryPreset(u32),
    SalaryDigit(char),
    SalaryBackspace,
    SalaryClear,
    SelectPet(PetKind),
    AdjustKnockInterval(i64),
    ToggleKnockItem(usize),
    AdjustKnockAmount(usize, i32),
    DeleteKnockItem(usize),
    KnockPrevPage,
    KnockNextPage,
    QuickKnockPhrase(usize),
    ClearCustomInput,
    KeyChar(char),
    KeyBackspace,
    SubmitCustom,
    AdjustReminderInterval(i64),
    PreviewReminderNow,
    ToggleReminderStyle,
    ToggleStealthMode,
    ToggleMustConfirm,
    ToggleReminder(usize),
    DeleteReminder(usize),
    RemPrevPage,
    RemNextPage,
    QuickRemPhrase(usize),
}

pub enum SettingsAction {
    Stay,
    SaveAndReturnToClock { preview_reminder: bool },
}

const QUICK_KNOCK_PHRASES: [&str; 5] = ["加薪", "快乐", "不加班", "发财", "早下班"];
const QUICK_REM_PHRASES: [&str; 4] = ["深呼吸", "伸懒腰", "吃水果", "放松眼睛"];
const KNOCK_STEPS: [u64; 8] = [2, 3, 4, 5, 8, 10, 15, 30];
const REMINDER_STEPS: [u64; 7] = [5, 10, 15, 20, 30, 45, 60];

fn save_btn_rect() -> RectF {
    RectF::new(WIDTH as f32 - MARGIN - 144.0, 18.0, 144.0, 46.0)
}

fn seg_tab_rect(idx: usize) -> RectF {
    let seg_x = MARGIN;
    let seg_y = 94.0;
    let seg_w = CONTENT_W;
    let seg_h = 56.0;
    let pad = 4.0;
    let gap = 4.0;
    let tw = (seg_w - 2.0 * pad - 2.0 * gap) / 3.0;
    RectF::new(seg_x + pad + (idx as f32) * (tw + gap), seg_y + pad, tw, seg_h - 2.0 * pad)
}

fn toggle_enabled_rect() -> RectF {
    RectF::new(WIDTH as f32 - MARGIN - 180.0, 178.0, 160.0, 46.0)
}

fn time_step_rect(row: usize, btn_idx: usize) -> RectF {
    let y = if row == 0 { 266.0 } else { 334.0 };
    let h = 48.0;
    let right_edge = WIDTH as f32 - MARGIN - 20.0;
    let step_w = 66.0;
    let gap = 8.0;
    let val_w = 104.0;
    let x_p30 = right_edge - step_w;
    let x_p5 = x_p30 - gap - step_w;
    let x_val = x_p5 - gap - val_w;
    let x_m5 = x_val - gap - step_w;
    let x_m30 = x_m5 - gap - step_w;
    let xs = [x_m30, x_m5, x_p5, x_p30];
    RectF::new(xs[btn_idx], y, step_w, h)
}

fn weekday_chip_rect(idx: usize) -> RectF {
    let lx = MARGIN + 20.0;
    let total_w = CONTENT_W - 40.0;
    let gap = 8.0;
    let cw = (total_w - 6.0 * gap) / 7.0;
    RectF::new(lx + (idx as f32) * (cw + gap), 418.0, cw, 50.0)
}

fn salary_clear_btn_rect() -> RectF {
    RectF::new(WIDTH as f32 - MARGIN - 116.0, 548.0, 96.0, 46.0)
}

const SALARY_PRESETS: [(&str, u32); 6] = [
    ("5千", 5000),
    ("8千", 8000),
    ("1万", 10000),
    ("1.5万", 15000),
    ("2万", 20000),
    ("3万", 30000),
];

fn salary_preset_rect(idx: usize) -> RectF {
    let lx = MARGIN + 20.0;
    let total_w = CONTENT_W - 40.0;
    let gap = 8.0;
    let cw = (total_w - 5.0 * gap) / 6.0;
    RectF::new(lx + (idx as f32) * (cw + gap), 664.0, cw, 44.0)
}

fn salary_keypad_rect(idx: usize) -> RectF {
    let r = idx / 3;
    let c = idx % 3;
    let lx = MARGIN + 20.0;
    let total_w = CONTENT_W - 40.0;
    let gap = 10.0;
    let cw = (total_w - 2.0 * gap) / 3.0;
    let ch = 58.0;
    RectF::new(lx + (c as f32) * (cw + gap), 724.0 + (r as f32) * (ch + 10.0), cw, ch)
}

fn pet_choice_rect(idx: usize) -> RectF {
    let right_edge = WIDTH as f32 - MARGIN - 20.0;
    let w = 114.0;
    let gap = 10.0;
    let x0 = right_edge - (3.0 * w + 2.0 * gap);
    RectF::new(x0 + (idx as f32) * (w + gap), 178.0, w, 46.0)
}

fn knock_interval_rect(is_plus: bool) -> RectF {
    let right_edge = WIDTH as f32 - MARGIN - 20.0;
    if is_plus {
        RectF::new(right_edge - 64.0, 236.0, 64.0, 44.0)
    } else {
        RectF::new(right_edge - 64.0 - 110.0 - 64.0, 236.0, 64.0, 44.0)
    }
}

fn knock_row_rect(row: usize) -> RectF {
    RectF::new(MARGIN + 16.0, 306.0 + (row as f32) * 54.0, CONTENT_W - 32.0, 48.0)
}

fn knock_toggle_rect(row: usize) -> RectF {
    let r = knock_row_rect(row);
    RectF::new(r.x, r.y, 190.0, r.h)
}

fn knock_amt_btn_rect(row: usize, btn_idx: usize) -> RectF {
    let r = knock_row_rect(row);
    let right = r.x + r.w;
    let bw = 54.0;
    let gap = 6.0;
    let val_w = 88.0;
    let x3 = right - bw;
    let x2 = x3 - gap - bw;
    let xv = x2 - gap - val_w;
    let x1 = xv - gap - bw;
    let x0 = x1 - gap - bw;
    let xs = [x0, x1, x2, x3];
    RectF::new(xs[btn_idx], r.y + 3.0, bw, r.h - 6.0)
}

fn knock_del_btn_rect(row: usize) -> RectF {
    let r = knock_row_rect(row);
    RectF::new(r.x + 196.0, r.y + 5.0, 54.0, r.h - 10.0)
}

fn list_page_rect(is_next: bool) -> RectF {
    if is_next {
        RectF::new(WIDTH as f32 - MARGIN - 140.0, 524.0, 140.0, 38.0)
    } else {
        RectF::new(MARGIN, 524.0, 140.0, 38.0)
    }
}

fn quick_knock_rect(idx: usize) -> RectF {
    let gap = 8.0;
    let cw = (CONTENT_W - 4.0 * gap) / 5.0;
    RectF::new(MARGIN + (idx as f32) * (cw + gap), 570.0, cw, 44.0)
}

fn custom_input_clear_rect() -> RectF {
    RectF::new(WIDTH as f32 - MARGIN - 104.0, 632.0, 92.0, 42.0)
}

// Tab 3 (Reminders 2.0) coordinates
fn rem_interval_rect(is_plus: bool) -> RectF {
    if is_plus {
        RectF::new(344.0, 178.0, 54.0, 40.0)
    } else {
        RectF::new(172.0, 178.0, 54.0, 40.0)
    }
}

fn rem_preview_rect() -> RectF {
    RectF::new(WIDTH as f32 - MARGIN - 188.0, 178.0, 170.0, 40.0)
}

fn rem_opt_rect(idx: usize) -> RectF {
    // 3 toggle options across CONTENT_W - 32 (682px) at y = 228, h = 40
    let lx = MARGIN + 16.0;
    let gap = 8.0;
    let w0 = 250.0f32;
    let w1 = 212.0f32;
    let w2 = (CONTENT_W - 32.0) - w0 - w1 - 2.0 * gap;
    match idx {
        0 => RectF::new(lx, 228.0, w0, 40.0),
        1 => RectF::new(lx + w0 + gap, 228.0, w1, 40.0),
        _ => RectF::new(lx + w0 + gap + w1 + gap, 228.0, w2, 40.0),
    }
}

fn rem_row_rect(row: usize) -> RectF {
    RectF::new(MARGIN + 16.0, 292.0 + (row as f32) * 56.0, CONTENT_W - 32.0, 50.0)
}

fn rem_del_rect(row: usize) -> RectF {
    let r = rem_row_rect(row);
    RectF::new(r.x + r.w - 68.0, r.y + 7.0, 60.0, r.h - 14.0)
}

fn quick_rem_rect(idx: usize) -> RectF {
    let gap = 10.0;
    let cw = (CONTENT_W - 3.0 * gap) / 4.0;
    RectF::new(MARGIN + (idx as f32) * (cw + gap), 570.0, cw, 44.0)
}

pub fn render_work_settings(fonts: &Fonts, st: &WorkSettingsState) -> Pixmap {
    let mut pm = Pixmap::new(WIDTH, HEIGHT).unwrap();
    pm.fill(Color::WHITE);

    draw_bold_cjk(&mut pm, fonts, 34.0, MARGIN, 18.0, "牛马模式设置", INK);
    let sbtn = save_btn_rect();
    fill_round_rect(&mut pm, sbtn.x, sbtn.y, sbtn.w, sbtn.h, 10.0, Some(INK), None);
    draw_centered_bold_cjk(&mut pm, fonts, 22.0, sbtn.x, sbtn.y, sbtn.w, sbtn.h, "保存返回", PAPER);
    stroke_line_butt(&mut pm, MARGIN, 78.0, WIDTH as f32 - MARGIN, 78.0, INK, 2.0);

    fill_round_rect(&mut pm, MARGIN, 94.0, CONTENT_W, 56.0, 10.0, Some(SURFACE), None);
    let tabs = [
        (SettingsTab::Schedule, "上班与薪资"),
        (SettingsTab::PetAndText, "木鱼与文案"),
        (SettingsTab::Reminders, "健康提醒"),
    ];
    for (i, (tab, lbl)) in tabs.iter().enumerate() {
        let tr = seg_tab_rect(i);
        let active = st.tab == *tab;
        if active {
            fill_round_rect(&mut pm, tr.x, tr.y, tr.w, tr.h, 7.0, Some(INK), None);
        }
        draw_centered_bold_cjk(
            &mut pm,
            fonts,
            22.0,
            tr.x,
            tr.y,
            tr.w,
            tr.h,
            lbl,
            if active { PAPER } else { INK },
        );
    }

    match st.tab {
        SettingsTab::Schedule => render_tab_schedule(&mut pm, fonts, st),
        SettingsTab::PetAndText => render_tab_pet_and_text(&mut pm, fonts, st),
        SettingsTab::Reminders => render_tab_reminders(&mut pm, fonts, st),
    }

    pm
}

fn draw_step_btn(pm: &mut Pixmap, fonts: &Fonts, r: RectF, label: &str) {
    fill_round_rect(pm, r.x, r.y, r.w, r.h, 8.0, Some(PAPER), Some((LINE_LIGHT, 1.4)));
    draw_centered_bold_num(pm, fonts, 19.0, r.x, r.y, r.w, r.h, label, INK);
}

fn render_tab_schedule(pm: &mut Pixmap, fonts: &Fonts, st: &WorkSettingsState) {
    fill_round_rect(pm, MARGIN, 166.0, CONTENT_W, 70.0, 14.0, Some(SURFACE), None);
    draw_bold_cjk(pm, fonts, 24.0, MARGIN + 20.0, 188.0, "时钟牛马模式（桌面宠物）", INK);
    let tb = toggle_enabled_rect();
    let on = st.cfg.enabled;
    fill_round_rect(
        pm,
        tb.x,
        tb.y,
        tb.w,
        tb.h,
        10.0,
        Some(if on { INK } else { PAPER }),
        if on { None } else { Some((LINE_LIGHT, 1.5)) },
    );
    draw_centered_bold_cjk(
        pm,
        fonts,
        22.0,
        tb.x,
        tb.y,
        tb.w,
        tb.h,
        if on { "已开启" } else { "已关闭" },
        if on { PAPER } else { INK_SUB },
    );

    fill_round_rect(pm, MARGIN, 248.0, CONTENT_W, 272.0, 14.0, Some(SURFACE), None);
    let rows = [
        ("上班时间", format_hm(st.cfg.start_minutes), 0usize),
        ("下班时间", format_hm(st.cfg.end_minutes), 1usize),
    ];
    for (title, val, r_idx) in rows {
        let y = if r_idx == 0 { 266.0 } else { 334.0 };
        draw_bold_cjk(pm, fonts, 24.0, MARGIN + 20.0, y + 10.0, title, INK);
        let labels = ["-30", "-5", "+5", "+30"];
        for (bi, lbl) in labels.iter().enumerate() {
            draw_step_btn(pm, fonts, time_step_rect(r_idx, bi), lbl);
        }
        let r_m5 = time_step_rect(r_idx, 1);
        let r_p5 = time_step_rect(r_idx, 2);
        let vx = r_m5.x + r_m5.w + 8.0;
        let vw = r_p5.x - 8.0 - vx;
        fill_round_rect(pm, vx, y, vw, 48.0, 8.0, Some(PAPER), Some((INK, 1.8)));
        draw_centered_bold_num(pm, fonts, 26.0, vx, y, vw, 48.0, &val, INK);
    }

    const WK_SHORT: [&str; 7] = ["一", "二", "三", "四", "五", "六", "日"];
    for (i, lbl) in WK_SHORT.iter().enumerate() {
        let r = weekday_chip_rect(i);
        let active = st.cfg.workdays[i];
        fill_round_rect(
            pm,
            r.x,
            r.y,
            r.w,
            r.h,
            10.0,
            Some(if active { INK } else { PAPER }),
            if active { None } else { Some((LINE_LIGHT, 1.4)) },
        );
        draw_centered_bold_cjk(
            pm,
            fonts,
            22.0,
            r.x,
            r.y,
            r.w,
            r.h,
            lbl,
            if active { PAPER } else { INK_SUB },
        );
    }
    let dur_mins = (st.cfg.end_minutes as i64 - st.cfg.start_minutes as i64).max(30);
    let wk_summary = format!(
        "每周工作 {} 天 · 每日 {}",
        st.cfg.workday_count(),
        format_duration_cn(dur_mins)
    );
    draw_bold_cjk(pm, fonts, 19.0, MARGIN + 20.0, 482.0, &wk_summary, INK_SUB);

    fill_round_rect(pm, MARGIN, 532.0, CONTENT_W, 472.0, 14.0, Some(SURFACE), None);
    draw_bold_cjk(pm, fonts, 23.0, MARGIN + 20.0, 558.0, "月薪 (元):", INK);

    let clr_r = salary_clear_btn_rect();
    let box_x = MARGIN + 150.0;
    let box_w = clr_r.x - 12.0 - box_x;
    fill_round_rect(pm, box_x, 548.0, box_w, 46.0, 8.0, Some(PAPER), Some((INK, 1.8)));
    if st.salary_input.is_empty() {
        draw_bold_cjk(
            pm,
            fonts,
            21.0,
            box_x + 14.0,
            560.0,
            "点击下方数字输入月薪",
            INK_DISABLED,
        );
    } else {
        draw_bold_num(
            pm,
            fonts,
            26.0,
            box_x + 14.0,
            556.0,
            &format!("¥ {}", st.salary_input),
            INK,
        );
    }
    fill_round_rect(pm, clr_r.x, clr_r.y, clr_r.w, clr_r.h, 8.0, Some(SURFACE_KEY), None);
    draw_centered_bold_cjk(pm, fonts, 20.0, clr_r.x, clr_r.y, clr_r.w, clr_r.h, "清空", INK);

    let calc_line = if st.cfg.monthly_salary > 0.0 {
        let m_days = st.cfg.monthly_work_days();
        let daily = st.cfg.monthly_salary / m_days;
        let per_sec = daily / st.cfg.daily_work_seconds();
        let per_knock = per_sec * (st.cfg.knock_interval_secs as f64);
        format!(
            "计薪 {:.2}天/月 · 日薪 ¥{:.2} · 每敲({}秒) +{}元",
            m_days,
            daily,
            st.cfg.knock_interval_secs,
            format_money_delta(per_knock)
        )
    } else {
        "输入月薪后，木鱼将自动计算每次敲击的工资 (+元)".to_string()
    };
    let fit_calc = truncate_text(&fonts.cjk_bold, &fonts.bold, 19.0, &calc_line, CONTENT_W - 40.0);
    draw_bold_cjk(pm, fonts, 19.0, MARGIN + 20.0, 616.0, &fit_calc, INK_SUB);

    for (i, &(lbl, val)) in SALARY_PRESETS.iter().enumerate() {
        let r = salary_preset_rect(i);
        let active = st.cfg.monthly_salary.round() as u32 == val;
        fill_round_rect(
            pm,
            r.x,
            r.y,
            r.w,
            r.h,
            8.0,
            Some(if active { INK } else { PAPER }),
            if active { None } else { Some((LINE_LIGHT, 1.2)) },
        );
        draw_centered_bold_cjk(
            pm,
            fonts,
            18.0,
            r.x,
            r.y,
            r.w,
            r.h,
            lbl,
            if active { PAPER } else { INK },
        );
    }

    const KEYPAD_LABELS: [&str; 12] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "清空", "0", "退格"];
    for (i, lbl) in KEYPAD_LABELS.iter().enumerate() {
        let r = salary_keypad_rect(i);
        let is_fn = i == 9 || i == 11;
        fill_round_rect(
            pm,
            r.x,
            r.y,
            r.w,
            r.h,
            10.0,
            Some(if is_fn { SURFACE_KEY } else { PAPER }),
            if is_fn { None } else { Some((LINE_LIGHT, 1.2)) },
        );
        if is_fn {
            draw_centered_bold_cjk(pm, fonts, 22.0, r.x, r.y, r.w, r.h, lbl, INK);
        } else {
            draw_centered_bold_num(pm, fonts, 28.0, r.x, r.y, r.w, r.h, lbl, INK);
        }
    }
}

fn render_tab_pet_and_text(pm: &mut Pixmap, fonts: &Fonts, st: &WorkSettingsState) {
    fill_round_rect(pm, MARGIN, 166.0, CONTENT_W, 128.0, 14.0, Some(SURFACE), None);
    draw_bold_cjk(pm, fonts, 22.0, MARGIN + 20.0, 188.0, "桌面宠物", INK);
    for (i, kind) in [PetKind::Ox, PetKind::Cat, PetKind::Capybara].iter().enumerate() {
        let r = pet_choice_rect(i);
        let active = st.cfg.pet_kind == *kind;
        fill_round_rect(
            pm,
            r.x,
            r.y,
            r.w,
            r.h,
            9.0,
            Some(if active { INK } else { PAPER }),
            if active { None } else { Some((LINE_LIGHT, 1.4)) },
        );
        draw_centered_bold_cjk(
            pm,
            fonts,
            20.0,
            r.x,
            r.y,
            r.w,
            r.h,
            kind.label(),
            if active { PAPER } else { INK },
        );
    }

    draw_bold_cjk(pm, fonts, 22.0, MARGIN + 20.0, 246.0, "敲木鱼间隔", INK);
    let r_minus = knock_interval_rect(false);
    let r_plus = knock_interval_rect(true);
    draw_step_btn(pm, fonts, r_minus, "-");
    draw_step_btn(pm, fonts, r_plus, "+");
    let vx = r_minus.x + r_minus.w + 8.0;
    let vw = r_plus.x - 8.0 - vx;
    fill_round_rect(pm, vx, 236.0, vw, 44.0, 8.0, Some(PAPER), Some((LINE_LIGHT, 1.4)));
    draw_centered_bold_cjk(
        pm,
        fonts,
        21.0,
        vx,
        236.0,
        vw,
        44.0,
        &format!("{} 秒", st.cfg.knock_interval_secs),
        INK,
    );

    const PER_PAGE: usize = 4;
    let total = st.cfg.knock_items.len();
    let total_pages = ((total + PER_PAGE - 1) / PER_PAGE).max(1);
    let page = st.knock_page.min(total_pages - 1);
    let start = page * PER_PAGE;
    let end = (start + PER_PAGE).min(total);

    for (row_i, idx) in (start..end).enumerate() {
        let item = &st.cfg.knock_items[idx];
        let rr = knock_row_rect(row_i);
        fill_round_rect(pm, rr.x, rr.y, rr.w, rr.h, 10.0, Some(SURFACE), None);

        let tr = knock_toggle_rect(row_i);
        fill_round_rect(
            pm,
            tr.x + 6.0,
            tr.y + 6.0,
            tr.w - 12.0,
            tr.h - 12.0,
            8.0,
            Some(if item.enabled { INK } else { PAPER }),
            if item.enabled { None } else { Some((LINE_LIGHT, 1.4)) },
        );
        let tag = format!("{} {}", if item.enabled { "✓" } else { "○" }, item.label);
        let fit_tag = truncate_text(&fonts.cjk_bold, &fonts.bold, 20.0, &tag, tr.w - 22.0);
        draw_centered_bold_cjk(
            pm,
            fonts,
            20.0,
            tr.x + 6.0,
            tr.y + 6.0,
            tr.w - 12.0,
            tr.h - 12.0,
            &fit_tag,
            if item.enabled { PAPER } else { INK_SUB },
        );

        if idx >= 5 {
            let dr = knock_del_btn_rect(row_i);
            fill_round_rect(pm, dr.x, dr.y, dr.w, dr.h, 7.0, Some(SURFACE_KEY), None);
            draw_centered_bold_cjk(pm, fonts, 17.0, dr.x, dr.y, dr.w, dr.h, "删", INK);
        }

        if item.is_salary {
            let info = if st.cfg.monthly_salary > 0.0 {
                let per_s =
                    (st.cfg.monthly_salary / st.cfg.monthly_work_days()) / st.cfg.daily_work_seconds();
                format!(
                    "按月薪自动计算 (+{}元)",
                    format_money_delta(per_s * st.cfg.knock_interval_secs as f64)
                )
            } else {
                "自动计算 (请先在「上班与薪资」设月薪)".to_string()
            };
            let fit_info = truncate_text(&fonts.cjk_bold, &fonts.bold, 18.0, &info, rr.w - 268.0);
            draw_bold_cjk(pm, fonts, 18.0, rr.x + 256.0, rr.y + 13.0, &fit_info, INK_SUB);
        } else {
            let labels = ["-10", "-1", "+1", "+10"];
            for (bi, lbl) in labels.iter().enumerate() {
                draw_step_btn(pm, fonts, knock_amt_btn_rect(row_i, bi), lbl);
            }
            let r_m1 = knock_amt_btn_rect(row_i, 1);
            let r_p1 = knock_amt_btn_rect(row_i, 2);
            let vx = r_m1.x + r_m1.w + 6.0;
            let vw = r_p1.x - 6.0 - vx;
            fill_round_rect(pm, vx, rr.y + 3.0, vw, rr.h - 6.0, 8.0, Some(PAPER), Some((INK, 1.8)));
            let amt_str = format!("+{}", format_amount_compact(item.amount));
            draw_centered_bold_num(pm, fonts, 21.0, vx, rr.y + 3.0, vw, rr.h - 6.0, &amt_str, INK);
        }
    }

    if total_pages > 1 {
        draw_list_pagination(pm, fonts, page, total_pages);
    } else if !st.status_msg.is_empty() {
        draw_bold_cjk(pm, fonts, 18.0, MARGIN + 16.0, 532.0, &st.status_msg, INK_SUB);
    }

    for (i, &phrase) in QUICK_KNOCK_PHRASES.iter().enumerate() {
        let r = quick_knock_rect(i);
        fill_round_rect(pm, r.x, r.y, r.w, r.h, 8.0, Some(SURFACE), Some((LINE_LIGHT, 1.2)));
        draw_centered_bold_cjk(pm, fonts, 19.0, r.x, r.y, r.w, r.h, &format!("+{}", phrase), INK);
    }

    draw_custom_input_bar(
        pm,
        fonts,
        &st.custom_knock_input,
        "输入自定义文案 (英文/数字) 或点上方词条",
    );
    draw_qwerty_keyboard(pm, fonts, "添加文案");
}

fn render_tab_reminders(pm: &mut Pixmap, fonts: &Fonts, st: &WorkSettingsState) {
    // Top Card: Frequency + Preview + 2.0 Reminder Style / Stealth / MustConfirm toggles
    fill_round_rect(pm, MARGIN, 166.0, CONTENT_W, 114.0, 14.0, Some(SURFACE), None);
    draw_bold_cjk(pm, fonts, 21.0, MARGIN + 16.0, 186.0, "提醒频率", INK);

    let r_minus = rem_interval_rect(false);
    let r_plus = rem_interval_rect(true);
    draw_step_btn(pm, fonts, r_minus, "-");
    draw_step_btn(pm, fonts, r_plus, "+");
    let vx = r_minus.x + r_minus.w + 6.0;
    let vw = r_plus.x - 6.0 - vx;
    fill_round_rect(pm, vx, 178.0, vw, 40.0, 8.0, Some(PAPER), Some((LINE_LIGHT, 1.4)));
    draw_centered_bold_cjk(
        pm,
        fonts,
        19.0,
        vx,
        178.0,
        vw,
        40.0,
        &format!("{} 分", st.cfg.reminder_interval_mins),
        INK,
    );

    let pbtn = rem_preview_rect();
    fill_round_rect(pm, pbtn.x, pbtn.y, pbtn.w, pbtn.h, 10.0, Some(INK), None);
    draw_centered_bold_cjk(pm, fonts, 18.0, pbtn.x, pbtn.y, pbtn.w, pbtn.h, "回时钟测试一条", PAPER);

    let style_lbl = if st.cfg.reminder_style == ReminderStyle::Fullscreen {
        "样式: 全屏反白强提醒"
    } else {
        "样式: 横幅条模式"
    };
    let stealth_lbl = if st.cfg.stealth_mode {
        "防社死暗语: 开"
    } else {
        "防社死暗语: 关"
    };
    let confirm_lbl = if st.cfg.must_confirm_reminder {
        "必须打卡: 开"
    } else {
        "必须打卡: 关"
    };
    let opts = [
        (style_lbl, st.cfg.reminder_style == ReminderStyle::Fullscreen),
        (stealth_lbl, st.cfg.stealth_mode),
        (confirm_lbl, st.cfg.must_confirm_reminder),
    ];
    for (i, &(lbl, active)) in opts.iter().enumerate() {
        let r = rem_opt_rect(i);
        fill_round_rect(
            pm,
            r.x,
            r.y,
            r.w,
            r.h,
            9.0,
            Some(if active { INK } else { PAPER }),
            if active { None } else { Some((LINE_LIGHT, 1.4)) },
        );
        draw_centered_bold_cjk(
            pm,
            fonts,
            17.0,
            r.x,
            r.y,
            r.w,
            r.h,
            lbl,
            if active { PAPER } else { INK },
        );
    }

    // Reminder list (4 per page)
    const PER_PAGE: usize = 4;
    let total = st.cfg.reminders.len();
    let total_pages = ((total + PER_PAGE - 1) / PER_PAGE).max(1);
    let page = st.rem_page.min(total_pages - 1);
    let start = page * PER_PAGE;
    let end = (start + PER_PAGE).min(total);

    for (row_i, idx) in (start..end).enumerate() {
        let item = &st.cfg.reminders[idx];
        let rr = rem_row_rect(row_i);
        fill_round_rect(pm, rr.x, rr.y, rr.w, rr.h, 10.0, Some(SURFACE), None);

        let badge_w = 108.0;
        fill_round_rect(
            pm,
            rr.x + 7.0,
            rr.y + 7.0,
            badge_w,
            rr.h - 14.0,
            8.0,
            Some(if item.enabled { INK } else { PAPER }),
            if item.enabled { None } else { Some((LINE_LIGHT, 1.4)) },
        );
        draw_centered_bold_cjk(
            pm,
            fonts,
            18.0,
            rr.x + 7.0,
            rr.y + 7.0,
            badge_w,
            rr.h - 14.0,
            if item.enabled { "✓ 已启用" } else { "已关闭" },
            if item.enabled { PAPER } else { INK_SUB },
        );

        let is_custom = matches!(item.kind, ReminderKind::Custom) && idx >= 5;
        let text_max = if is_custom { rr.w - 208.0 } else { rr.w - 138.0 };
        let title_str = format!("{} · {}", item.label, item.text);
        let fit = truncate_text(&fonts.cjk_bold, &fonts.bold, 19.0, &title_str, text_max);
        draw_bold_cjk(pm, fonts, 19.0, rr.x + 128.0, rr.y + 14.0, &fit, INK);

        if is_custom {
            let dr = rem_del_rect(row_i);
            fill_round_rect(pm, dr.x, dr.y, dr.w, dr.h, 7.0, Some(SURFACE_KEY), None);
            draw_centered_bold_cjk(pm, fonts, 17.0, dr.x, dr.y, dr.w, dr.h, "删除", INK);
        }
    }

    if total_pages > 1 {
        draw_list_pagination(pm, fonts, page, total_pages);
    } else if !st.status_msg.is_empty() {
        draw_bold_cjk(pm, fonts, 18.0, MARGIN + 16.0, 532.0, &st.status_msg, INK_SUB);
    }

    for (i, &phrase) in QUICK_REM_PHRASES.iter().enumerate() {
        let r = quick_rem_rect(i);
        fill_round_rect(pm, r.x, r.y, r.w, r.h, 8.0, Some(SURFACE), Some((LINE_LIGHT, 1.2)));
        draw_centered_bold_cjk(pm, fonts, 19.0, r.x, r.y, r.w, r.h, &format!("+{}", phrase), INK);
    }

    draw_custom_input_bar(
        pm,
        fonts,
        &st.custom_rem_input,
        "输入自定义提醒 (英文/数字) 或点上方词条",
    );
    draw_qwerty_keyboard(pm, fonts, "添加提醒");
}

fn draw_list_pagination(pm: &mut Pixmap, fonts: &Fonts, page: usize, total_pages: usize) {
    let pr = list_page_rect(false);
    let nr = list_page_rect(true);
    let prev_ok = page > 0;
    let next_ok = page + 1 < total_pages;
    if prev_ok {
        fill_round_rect(pm, pr.x, pr.y, pr.w, pr.h, 8.0, Some(SURFACE), None);
    }
    draw_centered_bold_cjk(
        pm,
        fonts,
        19.0,
        pr.x,
        pr.y,
        pr.w,
        pr.h,
        "‹ 上一页",
        if prev_ok { INK } else { INK_DISABLED },
    );

    let ptxt = format!("第 {} / {} 页", page + 1, total_pages);
    draw_centered_bold_cjk(
        pm,
        fonts,
        19.0,
        pr.x + pr.w,
        pr.y,
        nr.x - (pr.x + pr.w),
        pr.h,
        &ptxt,
        INK_SUB,
    );

    if next_ok {
        fill_round_rect(pm, nr.x, nr.y, nr.w, nr.h, 8.0, Some(SURFACE), None);
    }
    draw_centered_bold_cjk(
        pm,
        fonts,
        19.0,
        nr.x,
        nr.y,
        nr.w,
        nr.h,
        "下一页 ›",
        if next_ok { INK } else { INK_DISABLED },
    );
}

fn draw_custom_input_bar(pm: &mut Pixmap, fonts: &Fonts, input: &str, placeholder: &str) {
    let y = 626.0f32;
    let h = 54.0f32;
    fill_round_rect(pm, MARGIN, y, CONTENT_W, h, 10.0, Some(PAPER), Some((INK, 1.8)));
    if input.is_empty() {
        draw_bold_cjk(pm, fonts, 20.0, MARGIN + 16.0, y + 15.0, placeholder, INK_DISABLED);
    } else {
        draw_bold_num(pm, fonts, 24.0, MARGIN + 16.0, y + 12.0, input, INK);
        let cr = custom_input_clear_rect();
        fill_round_rect(pm, cr.x, cr.y, cr.w, cr.h, 8.0, Some(SURFACE), None);
        draw_centered_bold_cjk(pm, fonts, 18.0, cr.x, cr.y, cr.w, cr.h, "清空", INK_SUB);
    }
}

pub fn hit_test_work_settings(sx: u32, sy: u32, st: &WorkSettingsState) -> Option<WorkSettingsHit> {
    let x = sx as f32;
    let y = sy as f32;

    if save_btn_rect().contains(x, y) {
        return Some(WorkSettingsHit::SaveAndExit);
    }

    for (i, tab) in [SettingsTab::Schedule, SettingsTab::PetAndText, SettingsTab::Reminders]
        .iter()
        .enumerate()
    {
        if seg_tab_rect(i).contains(x, y) {
            return Some(WorkSettingsHit::SwitchTab(*tab));
        }
    }

    match st.tab {
        SettingsTab::Schedule => {
            if toggle_enabled_rect().contains(x, y) {
                return Some(WorkSettingsHit::ToggleEnabled);
            }
            let deltas = [-30i16, -5, 5, 30];
            for (bi, &d) in deltas.iter().enumerate() {
                if time_step_rect(0, bi).contains(x, y) {
                    return Some(WorkSettingsHit::AdjustStart(d));
                }
                if time_step_rect(1, bi).contains(x, y) {
                    return Some(WorkSettingsHit::AdjustEnd(d));
                }
            }
            for i in 0..7 {
                if weekday_chip_rect(i).contains(x, y) {
                    return Some(WorkSettingsHit::ToggleWeekday(i));
                }
            }
            if salary_clear_btn_rect().contains(x, y) {
                return Some(WorkSettingsHit::SalaryClear);
            }
            for (i, &(_, val)) in SALARY_PRESETS.iter().enumerate() {
                if salary_preset_rect(i).contains(x, y) {
                    return Some(WorkSettingsHit::SalaryPreset(val));
                }
            }
            const KEY_VALS: [Option<WorkSettingsHit>; 12] = [
                Some(WorkSettingsHit::SalaryDigit('1')),
                Some(WorkSettingsHit::SalaryDigit('2')),
                Some(WorkSettingsHit::SalaryDigit('3')),
                Some(WorkSettingsHit::SalaryDigit('4')),
                Some(WorkSettingsHit::SalaryDigit('5')),
                Some(WorkSettingsHit::SalaryDigit('6')),
                Some(WorkSettingsHit::SalaryDigit('7')),
                Some(WorkSettingsHit::SalaryDigit('8')),
                Some(WorkSettingsHit::SalaryDigit('9')),
                Some(WorkSettingsHit::SalaryClear),
                Some(WorkSettingsHit::SalaryDigit('0')),
                Some(WorkSettingsHit::SalaryBackspace),
            ];
            for (i, hit_opt) in KEY_VALS.into_iter().enumerate() {
                if salary_keypad_rect(i).contains(x, y) {
                    return hit_opt;
                }
            }
        }
        SettingsTab::PetAndText => {
            for (i, kind) in [PetKind::Ox, PetKind::Cat, PetKind::Capybara].iter().enumerate() {
                if pet_choice_rect(i).contains(x, y) {
                    return Some(WorkSettingsHit::SelectPet(*kind));
                }
            }
            if knock_interval_rect(false).contains(x, y) {
                return Some(WorkSettingsHit::AdjustKnockInterval(-1));
            }
            if knock_interval_rect(true).contains(x, y) {
                return Some(WorkSettingsHit::AdjustKnockInterval(1));
            }

            const PER_PAGE: usize = 4;
            let total = st.cfg.knock_items.len();
            let total_pages = ((total + PER_PAGE - 1) / PER_PAGE).max(1);
            let page = st.knock_page.min(total_pages - 1);
            let start = page * PER_PAGE;
            let count = (total - start).min(PER_PAGE);

            for row_i in 0..count {
                let idx = start + row_i;
                if knock_toggle_rect(row_i).contains(x, y) {
                    return Some(WorkSettingsHit::ToggleKnockItem(idx));
                }
                if idx >= 5 && knock_del_btn_rect(row_i).contains(x, y) {
                    return Some(WorkSettingsHit::DeleteKnockItem(idx));
                }
                if !st.cfg.knock_items[idx].is_salary {
                    let deltas = [-10, -1, 1, 10];
                    for (bi, &d) in deltas.iter().enumerate() {
                        if knock_amt_btn_rect(row_i, bi).contains(x, y) {
                            return Some(WorkSettingsHit::AdjustKnockAmount(idx, d));
                        }
                    }
                }
            }

            if total_pages > 1 {
                if page > 0 && list_page_rect(false).contains(x, y) {
                    return Some(WorkSettingsHit::KnockPrevPage);
                }
                if page + 1 < total_pages && list_page_rect(true).contains(x, y) {
                    return Some(WorkSettingsHit::KnockNextPage);
                }
            }

            for i in 0..QUICK_KNOCK_PHRASES.len() {
                if quick_knock_rect(i).contains(x, y) {
                    return Some(WorkSettingsHit::QuickKnockPhrase(i));
                }
            }
            if !st.custom_knock_input.is_empty() && custom_input_clear_rect().contains(x, y) {
                return Some(WorkSettingsHit::ClearCustomInput);
            }
            if let Some(act) = hit_test_qwerty(x, y) {
                return Some(match act {
                    QwertyAction::Char(c) => WorkSettingsHit::KeyChar(c),
                    QwertyAction::Backspace => WorkSettingsHit::KeyBackspace,
                    QwertyAction::Clear => WorkSettingsHit::ClearCustomInput,
                    QwertyAction::Submit => WorkSettingsHit::SubmitCustom,
                });
            }
        }
        SettingsTab::Reminders => {
            if rem_interval_rect(false).contains(x, y) {
                return Some(WorkSettingsHit::AdjustReminderInterval(-1));
            }
            if rem_interval_rect(true).contains(x, y) {
                return Some(WorkSettingsHit::AdjustReminderInterval(1));
            }
            if rem_preview_rect().contains(x, y) {
                return Some(WorkSettingsHit::PreviewReminderNow);
            }
            if rem_opt_rect(0).contains(x, y) {
                return Some(WorkSettingsHit::ToggleReminderStyle);
            }
            if rem_opt_rect(1).contains(x, y) {
                return Some(WorkSettingsHit::ToggleStealthMode);
            }
            if rem_opt_rect(2).contains(x, y) {
                return Some(WorkSettingsHit::ToggleMustConfirm);
            }

            const PER_PAGE: usize = 4;
            let total = st.cfg.reminders.len();
            let total_pages = ((total + PER_PAGE - 1) / PER_PAGE).max(1);
            let page = st.rem_page.min(total_pages - 1);
            let start = page * PER_PAGE;
            let count = (total - start).min(PER_PAGE);

            for row_i in 0..count {
                let idx = start + row_i;
                let is_custom = matches!(st.cfg.reminders[idx].kind, ReminderKind::Custom) && idx >= 5;
                if is_custom && rem_del_rect(row_i).contains(x, y) {
                    return Some(WorkSettingsHit::DeleteReminder(idx));
                }
                if rem_row_rect(row_i).contains(x, y) {
                    return Some(WorkSettingsHit::ToggleReminder(idx));
                }
            }

            if total_pages > 1 {
                if page > 0 && list_page_rect(false).contains(x, y) {
                    return Some(WorkSettingsHit::RemPrevPage);
                }
                if page + 1 < total_pages && list_page_rect(true).contains(x, y) {
                    return Some(WorkSettingsHit::RemNextPage);
                }
            }

            for i in 0..QUICK_REM_PHRASES.len() {
                if quick_rem_rect(i).contains(x, y) {
                    return Some(WorkSettingsHit::QuickRemPhrase(i));
                }
            }
            if !st.custom_rem_input.is_empty() && custom_input_clear_rect().contains(x, y) {
                return Some(WorkSettingsHit::ClearCustomInput);
            }
            if let Some(act) = hit_test_qwerty(x, y) {
                return Some(match act {
                    QwertyAction::Char(c) => WorkSettingsHit::KeyChar(c),
                    QwertyAction::Backspace => WorkSettingsHit::KeyBackspace,
                    QwertyAction::Clear => WorkSettingsHit::ClearCustomInput,
                    QwertyAction::Submit => WorkSettingsHit::SubmitCustom,
                });
            }
        }
    }

    None
}

fn step_choice(cur: u64, choices: &[u64], dir: i64) -> u64 {
    let idx = choices
        .iter()
        .enumerate()
        .min_by_key(|(_, &v)| (v as i64 - cur as i64).abs())
        .map(|(i, _)| i)
        .unwrap_or(0);
    let next = if dir > 0 {
        (idx + 1).min(choices.len() - 1)
    } else {
        idx.saturating_sub(1)
    };
    choices[next]
}

pub fn apply_work_settings_hit(st: &mut WorkSettingsState, hit: WorkSettingsHit) -> SettingsAction {
    st.status_msg.clear();
    match hit {
        WorkSettingsHit::SaveAndExit => {
            st.cfg.sanitize();
            return SettingsAction::SaveAndReturnToClock {
                preview_reminder: false,
            };
        }
        WorkSettingsHit::SwitchTab(tab) => {
            st.tab = tab;
        }
        WorkSettingsHit::ToggleEnabled => {
            st.cfg.enabled = !st.cfg.enabled;
        }
        WorkSettingsHit::AdjustStart(delta) => {
            let next = (st.cfg.start_minutes as i16 + delta).clamp(0, 23 * 60 + 25) as u16;
            st.cfg.start_minutes = next;
            if st.cfg.end_minutes < st.cfg.start_minutes + 30 {
                st.cfg.end_minutes = (st.cfg.start_minutes + 30).min(23 * 60 + 55);
            }
        }
        WorkSettingsHit::AdjustEnd(delta) => {
            let min_end = (st.cfg.start_minutes + 30) as i16;
            let next = (st.cfg.end_minutes as i16 + delta).clamp(min_end, 23 * 60 + 55) as u16;
            st.cfg.end_minutes = next;
        }
        WorkSettingsHit::ToggleWeekday(idx) => {
            if idx < 7 {
                let active_cnt = st.cfg.workday_count();
                if !st.cfg.workdays[idx] || active_cnt > 1 {
                    st.cfg.workdays[idx] = !st.cfg.workdays[idx];
                }
            }
        }
        WorkSettingsHit::SalaryPreset(val) => {
            st.salary_input = val.to_string();
            st.sync_salary_from_input();
        }
        WorkSettingsHit::SalaryDigit(ch) => {
            if st.salary_input.len() < 7 {
                if st.salary_input == "0" {
                    st.salary_input.clear();
                }
                st.salary_input.push(ch);
                st.sync_salary_from_input();
            }
        }
        WorkSettingsHit::SalaryBackspace => {
            st.salary_input.pop();
            st.sync_salary_from_input();
        }
        WorkSettingsHit::SalaryClear => {
            st.salary_input.clear();
            st.sync_salary_from_input();
        }
        WorkSettingsHit::SelectPet(kind) => {
            st.cfg.pet_kind = kind;
        }
        WorkSettingsHit::AdjustKnockInterval(dir) => {
            st.cfg.knock_interval_secs = step_choice(st.cfg.knock_interval_secs, &KNOCK_STEPS, dir);
        }
        WorkSettingsHit::ToggleKnockItem(idx) => {
            if let Some(it) = st.cfg.knock_items.get_mut(idx) {
                it.enabled = !it.enabled;
            }
        }
        WorkSettingsHit::AdjustKnockAmount(idx, delta) => {
            if let Some(it) = st.cfg.knock_items.get_mut(idx) {
                let next = (it.amount + delta as f64).clamp(1.0, 9999.0);
                it.amount = next;
            }
        }
        WorkSettingsHit::DeleteKnockItem(idx) => {
            if idx >= 5 && idx < st.cfg.knock_items.len() {
                st.cfg.knock_items.remove(idx);
                let total_pages = ((st.cfg.knock_items.len() + 3) / 4).max(1);
                if st.knock_page >= total_pages {
                    st.knock_page = total_pages - 1;
                }
            }
        }
        WorkSettingsHit::KnockPrevPage => {
            st.knock_page = st.knock_page.saturating_sub(1);
        }
        WorkSettingsHit::KnockNextPage => {
            let total_pages = ((st.cfg.knock_items.len() + 3) / 4).max(1);
            if st.knock_page + 1 < total_pages {
                st.knock_page += 1;
            }
        }
        WorkSettingsHit::QuickKnockPhrase(i) => {
            if let Some(&phrase) = QUICK_KNOCK_PHRASES.get(i) {
                add_or_enable_knock(&mut st.cfg, phrase);
                st.knock_page = ((st.cfg.knock_items.len() + 3) / 4).saturating_sub(1);
                st.status_msg = format!("已添加/启用「{}」", phrase);
            }
        }
        WorkSettingsHit::ClearCustomInput => match st.tab {
            SettingsTab::PetAndText => st.custom_knock_input.clear(),
            SettingsTab::Reminders => st.custom_rem_input.clear(),
            _ => {}
        },
        WorkSettingsHit::KeyChar(ch) => match st.tab {
            SettingsTab::PetAndText => {
                if st.custom_knock_input.len() < 16 {
                    let c = if st.custom_knock_input.is_empty() || st.custom_knock_input.ends_with(' ') {
                        ch.to_ascii_uppercase()
                    } else {
                        ch.to_ascii_lowercase()
                    };
                    st.custom_knock_input.push(c);
                }
            }
            SettingsTab::Reminders => {
                if st.custom_rem_input.len() < 24 {
                    let c = if st.custom_rem_input.is_empty() || st.custom_rem_input.ends_with(' ') {
                        ch.to_ascii_uppercase()
                    } else {
                        ch.to_ascii_lowercase()
                    };
                    st.custom_rem_input.push(c);
                }
            }
            _ => {}
        },
        WorkSettingsHit::KeyBackspace => match st.tab {
            SettingsTab::PetAndText => {
                st.custom_knock_input.pop();
            }
            SettingsTab::Reminders => {
                st.custom_rem_input.pop();
            }
            _ => {}
        },
        WorkSettingsHit::SubmitCustom => match st.tab {
            SettingsTab::PetAndText => {
                let txt = st.custom_knock_input.trim().to_string();
                if !txt.is_empty() {
                    add_or_enable_knock(&mut st.cfg, &txt);
                    st.custom_knock_input.clear();
                    st.knock_page = ((st.cfg.knock_items.len() + 3) / 4).saturating_sub(1);
                    st.status_msg = format!("已添加文案「{}」", txt);
                }
            }
            SettingsTab::Reminders => {
                let txt = st.custom_rem_input.trim().to_string();
                if !txt.is_empty() {
                    st.cfg.reminders.push(ReminderItem {
                        kind: ReminderKind::Custom,
                        label: txt.clone(),
                        text: format!("{}！摸鱼也要注意节奏", txt),
                        enabled: true,
                    });
                    st.custom_rem_input.clear();
                    st.rem_page = ((st.cfg.reminders.len() + 3) / 4).saturating_sub(1);
                    st.status_msg = format!("已添加提醒「{}」", txt);
                }
            }
            _ => {}
        },
        WorkSettingsHit::AdjustReminderInterval(dir) => {
            st.cfg.reminder_interval_mins =
                step_choice(st.cfg.reminder_interval_mins, &REMINDER_STEPS, dir);
        }
        WorkSettingsHit::PreviewReminderNow => {
            st.cfg.sanitize();
            return SettingsAction::SaveAndReturnToClock {
                preview_reminder: true,
            };
        }
        WorkSettingsHit::ToggleReminderStyle => {
            st.cfg.reminder_style = if st.cfg.reminder_style == ReminderStyle::Fullscreen {
                ReminderStyle::Banner
            } else {
                ReminderStyle::Fullscreen
            };
        }
        WorkSettingsHit::ToggleStealthMode => {
            st.cfg.stealth_mode = !st.cfg.stealth_mode;
        }
        WorkSettingsHit::ToggleMustConfirm => {
            st.cfg.must_confirm_reminder = !st.cfg.must_confirm_reminder;
        }
        WorkSettingsHit::ToggleReminder(idx) => {
            if let Some(r) = st.cfg.reminders.get_mut(idx) {
                r.enabled = !r.enabled;
            }
        }
        WorkSettingsHit::DeleteReminder(idx) => {
            if idx >= 5 && idx < st.cfg.reminders.len() {
                st.cfg.reminders.remove(idx);
                let total_pages = ((st.cfg.reminders.len() + 3) / 4).max(1);
                if st.rem_page >= total_pages {
                    st.rem_page = total_pages - 1;
                }
            }
        }
        WorkSettingsHit::RemPrevPage => {
            st.rem_page = st.rem_page.saturating_sub(1);
        }
        WorkSettingsHit::RemNextPage => {
            let total_pages = ((st.cfg.reminders.len() + 3) / 4).max(1);
            if st.rem_page + 1 < total_pages {
                st.rem_page += 1;
            }
        }
        WorkSettingsHit::QuickRemPhrase(i) => {
            if let Some(&phrase) = QUICK_REM_PHRASES.get(i) {
                st.cfg.reminders.push(ReminderItem {
                    kind: ReminderKind::Custom,
                    label: phrase.to_string(),
                    text: format!("{}时间到！打工人劳逸结合", phrase),
                    enabled: true,
                });
                st.rem_page = ((st.cfg.reminders.len() + 3) / 4).saturating_sub(1);
                st.status_msg = format!("已添加提醒「{}」", phrase);
            }
        }
    }
    SettingsAction::Stay
}

fn add_or_enable_knock(cfg: &mut WorkModeConfig, label: &str) {
    if let Some(existing) = cfg.knock_items.iter_mut().find(|it| it.label == label) {
        existing.enabled = true;
    } else {
        cfg.knock_items.push(KnockItem {
            label: label.to_string(),
            amount: 1.0,
            is_salary: false,
            enabled: true,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn center(r: RectF) -> (u32, u32) {
        ((r.x + r.w * 0.5) as u32, (r.y + r.h * 0.5) as u32)
    }

    #[test]
    fn test_clock_hit_testing() {
        let (wx, wy) = center(clock_footer_rect(0));
        assert_eq!(hit_test_clock(wx, wy, true), ClockHit::BackWeather);
        assert_eq!(hit_test_clock(wx, wy, false), ClockHit::BackWeather);

        let (tx, ty) = center(clock_footer_rect(1));
        assert_eq!(hit_test_clock(tx, ty, true), ClockHit::ToggleWorkMode);
        assert_eq!(hit_test_clock(tx, ty, false), ClockHit::ToggleWorkMode);

        let (sx, sy) = center(clock_footer_rect(2));
        assert_eq!(hit_test_clock(sx, sy, true), ClockHit::OpenSettings);

        let (tbx, tby) = center(work_topbar_rect());
        assert_eq!(hit_test_clock(tbx, tby, true), ClockHit::BackWeather);

        let (hx, hy) = center(work_hero_rect());
        assert_eq!(hit_test_clock(hx, hy, true), ClockHit::ToggleHeroMode);
        assert_eq!(hit_test_clock(hx, hy, false), ClockHit::BackWeather);

        let (rx, ry) = center(clock_reminder_rect());
        assert_eq!(hit_test_clock(rx, ry, true), ClockHit::CycleReminder);
        assert_eq!(hit_test_clock(rx, ry, false), ClockHit::BackWeather);

        let (px, py) = center(clock_pet_stage_rect());
        assert_eq!(hit_test_clock(px, py, true), ClockHit::ManualKnock);
        assert_eq!(hit_test_clock(px, py, false), ClockHit::BackWeather);
    }

    #[test]
    fn test_fullscreen_hit_testing() {
        let (cx, cy) = center(fs_cta_rect(false));
        assert_eq!(
            hit_test_fullscreen_reminder(cx, cy, FullscreenMode::Reminder, true),
            Some(FullscreenHit::DoneOrBack)
        );
        let (dx, dy) = center(fs_kegel_dots_rect());
        assert_eq!(
            hit_test_fullscreen_reminder(dx, dy, FullscreenMode::Reminder, true),
            Some(FullscreenHit::TapKegelDots)
        );
        assert_eq!(
            hit_test_fullscreen_reminder(dx, dy, FullscreenMode::Reminder, false),
            None
        );
        let (nx, ny) = center(fs_next_btn_rect());
        assert_eq!(
            hit_test_fullscreen_reminder(nx, ny, FullscreenMode::Reminder, true),
            Some(FullscreenHit::NextReminder)
        );
        let (sx, sy) = center(fs_stealth_btn_rect());
        assert_eq!(
            hit_test_fullscreen_reminder(sx, sy, FullscreenMode::Reminder, true),
            Some(FullscreenHit::ToggleStealth)
        );
        let (ocx, ocy) = center(fs_cta_rect(true));
        assert_eq!(
            hit_test_fullscreen_reminder(ocx, ocy, FullscreenMode::OffWork, false),
            Some(FullscreenHit::DoneOrBack)
        );
    }

    #[test]
    fn test_work_settings_interactions() {
        let mut st = WorkSettingsState::from_config(&WorkModeConfig::default());
        assert_eq!(st.cfg.start_minutes, 8 * 60 + 30);

        let (ax, ay) = center(time_step_rect(0, 2));
        let hit = hit_test_work_settings(ax, ay, &st).unwrap();
        assert_eq!(hit, WorkSettingsHit::AdjustStart(5));
        apply_work_settings_hit(&mut st, hit);
        assert_eq!(st.cfg.start_minutes, 8 * 60 + 35);

        let (px, py) = center(salary_preset_rect(2));
        let h2 = hit_test_work_settings(px, py, &st).unwrap();
        apply_work_settings_hit(&mut st, h2);
        assert_eq!(st.cfg.monthly_salary, 10000.0);

        let (t2x, t2y) = center(seg_tab_rect(2));
        let h_tab2 = hit_test_work_settings(t2x, t2y, &st).unwrap();
        apply_work_settings_hit(&mut st, h_tab2);
        assert_eq!(st.tab, SettingsTab::Reminders);

        let (stx, sty) = center(rem_opt_rect(1));
        let h_st = hit_test_work_settings(stx, sty, &st).unwrap();
        assert_eq!(h_st, WorkSettingsHit::ToggleStealthMode);
        apply_work_settings_hit(&mut st, h_st);
        assert!(st.cfg.stealth_mode);
    }
}
