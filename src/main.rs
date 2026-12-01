//! VOID — Command Center
//!
//! A Rune-native desktop UI prototype for the VOID school administration
//! workspace. The screens and controls are local preview data; no live
//! Supabase requests are made by this build.

#![forbid(unsafe_code)]

use rune::tok::type_;
use rune::{AppSpec, Color, Cx, El, Pixels, ScrollSpec, SurfaceFit, col, el, row, text};

const BG: Color = Color { r: 0.008, g: 0.010, b: 0.018, a: 1.0 };
const SIDEBAR: Color = Color { r: 0.014, g: 0.017, b: 0.029, a: 1.0 };
const PANEL: Color = Color { r: 0.025, g: 0.030, b: 0.047, a: 1.0 };
const PANEL_HI: Color = Color { r: 0.038, g: 0.044, b: 0.066, a: 1.0 };
const STROKE: Color = Color { r: 0.090, g: 0.105, b: 0.145, a: 1.0 };
const WHITE: Color = Color { r: 0.925, g: 0.945, b: 0.985, a: 1.0 };
const MUTED: Color = Color { r: 0.430, g: 0.475, b: 0.570, a: 1.0 };
const CYAN: Color = Color { r: 0.055, g: 0.820, b: 0.965, a: 1.0 };
const BLUE: Color = Color { r: 0.245, g: 0.430, b: 1.000, a: 1.0 };
const VIOLET: Color = Color { r: 0.610, g: 0.315, b: 0.985, a: 1.0 };
const MAGENTA: Color = Color { r: 0.985, g: 0.175, b: 0.705, a: 1.0 };
const MINT: Color = Color { r: 0.080, g: 0.840, b: 0.665, a: 1.0 };
const AMBER: Color = Color { r: 0.985, g: 0.665, b: 0.205, a: 1.0 };
const RED: Color = Color { r: 0.970, g: 0.255, b: 0.390, a: 1.0 };

const PAGES: [(&str, &str); 6] = [
    ("◈", "Overview"),
    ("▦", "Photo library"),
    ("◇", "Website content"),
    ("♙", "Team access"),
    ("≋", "Audit trail"),
    ("⚙", "Settings"),
];

struct State {
    page: usize,
    period: usize,
    show_notice: bool,
    mfa_enabled: bool,
    alerts_enabled: bool,
    logo: Pixels,
}

impl Default for State {
    fn default() -> Self {
        let logo = Pixels::new();
        logo.set(420, 420, include_bytes!("../assets/void-icon.rgba").to_vec());
        Self {
            page: 0,
            period: 0,
            show_notice: false,
            mfa_enabled: true,
            alerts_enabled: true,
            logo,
        }
    }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let main = col()
        .key("main-area")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .fill(BG)
        .child(topbar(s))
        .child(
            col()
                .key("page-viewport")
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(page_body(s)),
        );

    row()
        .key("void-root")
        .w_full()
        .h_full()
        .fill(BG)
        .child(sidebar(s))
        .child(main)
}

fn sidebar(s: &State) -> El {
    let mut navigation = col().key("navigation").gap(6.0);
    for (index, (glyph, label)) in PAGES.iter().enumerate() {
        navigation = navigation.child(nav_item(s, index, glyph, label));
    }

    col()
        .key("sidebar")
        .w(246.0)
        .h_full()
        .padding(18.0)
        .gap(24.0)
        .fill(SIDEBAR)
        .border_sides([0.0, 1.0, 0.0, 0.0], STROKE)
        .child(
            row()
                .key("brand-lockup")
                .gap(12.0)
                .center_y()
                .child(
                    el()
                        .key("brand-icon")
                        .size(48.0, 48.0)
                        .radius(13.0)
                        .fill(BG)
                        .border(1.0, STROKE)
                        .shadow(0.0, 20.0, VIOLET.alpha(0.16))
                        .pixels_fit(&s.logo, SurfaceFit::Fit),
                )
                .child(
                    col()
                        .gap(3.0)
                        .child(text("VOID").font(type_::TITLE).color(WHITE))
                        .child(text("SCHOOL WORKSPACE").font(type_::LABEL).color(MUTED)),
                ),
        )
        .child(
            col()
                .gap(10.0)
                .child(text("WORKSPACE").font(type_::LABEL).color(MUTED))
                .child(navigation),
        )
        .child(el().grow(1.0).min_h(18.0))
        .child(
            col()
                .padding(14.0)
                .gap(10.0)
                .radius(16.0)
                .fill(PANEL)
                .border_gradient(1.0, VIOLET.alpha(0.38), STROKE)
                .shadow(0.0, 24.0, BLUE.alpha(0.10))
                .child(row().center_y().gap(8.0).child(status_dot(MINT)).child(text("LOCAL PREVIEW").font(type_::LABEL).color(MINT)))
                .child(text("Backend not connected").font(type_::BODY).color(WHITE))
                .child(text("Screens use sample data only.").font(type_::LABEL).color(MUTED)),
        )
        .child(
            row()
                .gap(10.0)
                .center_y()
                .padding(6.0)
                .child(
                    el()
                        .size(34.0, 34.0)
                        .radius(17.0)
                        .fill(CYAN.alpha(0.15))
                        .border(1.0, CYAN.alpha(0.35))
                        .center()
                        .child(text("G").font(type_::LABEL).color(CYAN)),
                )
                .child(
                    col()
                        .gap(2.0)
                        .child(text("Workspace owner").font(type_::LABEL).color(WHITE))
                        .child(text("Local session").font(type_::LABEL).color(MUTED)),
                ),
        )
}

fn nav_item(s: &State, index: usize, glyph: &'static str, label: &'static str) -> El {
    let active = s.page == index;
    let tint = if active { CYAN } else { MUTED };
    row()
        .key(format!("nav-{index}"))
        .w_full()
        .h(44.0)
        .px(10.0)
        .gap(11.0)
        .center_y()
        .radius(12.0)
        .fill(if active { CYAN.alpha(0.105) } else { Color::TRANSPARENT })
        .border(if active { 1.0 } else { 0.0 }, if active { CYAN.alpha(0.28) } else { Color::TRANSPARENT })
        .child(
            el()
                .size(30.0, 30.0)
                .radius(9.0)
                .fill(if active { CYAN.alpha(0.16) } else { PANEL_HI })
                .center()
                .child(text(glyph).font(type_::BODY).color(tint)),
        )
        .child(text(label).font(type_::LABEL).color(if active { WHITE } else { MUTED }))
        .on_press(move |state: &mut State| {
            state.page = index;
            state.show_notice = false;
        })
}

fn topbar(s: &State) -> El {
    row()
        .key("topbar")
        .w_full()
        .h(70.0)
        .px(26.0)
        .center_y()
        .justify_between()
        .fill(BG)
        .border_sides([0.0, 0.0, 1.0, 0.0], STROKE)
        .child(
            row()
                .center_y()
                .gap(9.0)
                .child(text("VOID").font(type_::LABEL).color(MUTED))
                .child(text("/").font(type_::LABEL).color(STROKE))
                .child(text(PAGES[s.page].1).font(type_::BODY).color(WHITE)),
        )
        .child(
            row()
                .center_y()
                .gap(10.0)
                .child(
                    row()
                        .h(36.0)
                        .px(12.0)
                        .gap(9.0)
                        .center_y()
                        .radius(11.0)
                        .fill(PANEL)
                        .border(1.0, STROKE)
                        .child(text("⌕").font(type_::BODY).color(MUTED))
                        .child(text("Search workspace").font(type_::LABEL).color(MUTED)),
                )
                .child(
                    row()
                        .key("notifications")
                        .size(38.0, 38.0)
                        .center()
                        .radius(11.0)
                        .fill(PANEL)
                        .border(1.0, STROKE)
                        .child(text("◌").font(type_::BODY).color(WHITE))
                        .on_press(|state: &mut State| state.show_notice = true),
                )
                .child(
                    el()
                        .size(34.0, 34.0)
                        .radius(17.0)
                        .fill(VIOLET.alpha(0.18))
                        .border(1.0, VIOLET.alpha(0.42))
                        .center()
                        .child(text("G").font(type_::LABEL).color(WHITE)),
                ),
        )
}

fn page_body(s: &State) -> El {
    let mut body = col().key("page-body").w_full().padding(28.0).gap(22.0);
    if s.show_notice {
        body = body.child(preview_notice());
    }
    match s.page {
        1 => body.child(gallery_page()),
        2 => body.child(content_page()),
        3 => body.child(team_page()),
        4 => body.child(audit_page()),
        5 => body.child(settings_page(s)),
        _ => body.child(overview_page(s)),
    }
}

fn page_intro(overline: &'static str, title: &'static str, detail: &'static str, action: &'static str) -> El {
    row()
        .w_full()
        .justify_between()
        .center_y()
        .child(
            col()
                .gap(7.0)
                .child(text(overline).font(type_::LABEL).color(CYAN))
                .child(text(title).font(type_::TITLE).color(WHITE))
                .child(text(detail).font(type_::BODY).color(MUTED)),
        )
        .child(primary_action(action))
}

fn primary_action(label: &'static str) -> El {
    row()
        .key("primary-action")
        .h(40.0)
        .px(15.0)
        .center_y()
        .gap(8.0)
        .radius(11.0)
        .fill(CYAN.alpha(0.16))
        .border_gradient(1.0, CYAN.alpha(0.75), VIOLET.alpha(0.45))
        .shadow(0.0, 18.0, CYAN.alpha(0.14))
        .child(text("＋").font(type_::BODY).color(CYAN))
        .child(text(label).font(type_::LABEL).color(WHITE))
        .on_press(|state: &mut State| state.show_notice = true)
}

fn overview_page(s: &State) -> El {
    col()
        .gap(20.0)
        .child(page_intro(
            "SYSTEM OVERVIEW  /  01",
            "Command center",
            "A clear view of your school workspace, content and access controls.",
            "Quick action",
        ))
        .child(
            row()
                .gap(14.0)
                .child(metric_card("Published photos", "148", "+12.8%", "▧", CYAN))
                .child(metric_card("Content fields", "70", "Allowlisted", "◇", VIOLET))
                .child(metric_card("Team seats", "01 / 05", "Preview capacity", "♙", MAGENTA))
                .child(metric_card("Security events", "0", "No sample alerts", "⌁", MINT)),
        )
        .child(
            row()
                .h(304.0)
                .gap(14.0)
                .child(activity_chart(s.period))
                .child(system_health()),
        )
        .child(recent_activity()),
}

fn metric_card(title: &'static str, value: &'static str, detail: &'static str, glyph: &'static str, accent: Color) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .padding(17.0)
        .gap(12.0)
        .radius(17.0)
        .fill(PANEL)
        .border_gradient(1.0, accent.alpha(0.48), STROKE)
        .shadow(0.0, 24.0, accent.alpha(0.11))
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(text(title).font(type_::LABEL).color(MUTED))
                .child(
                    el()
                        .size(32.0, 32.0)
                        .radius(10.0)
                        .fill(accent.alpha(0.15))
                        .center()
                        .child(text(glyph).font(type_::BODY).color(accent)),
                ),
        )
        .child(text(value).font(type_::TITLE).color(WHITE))
        .child(
            row()
                .center_y()
                .gap(7.0)
                .child(text(detail).font(type_::LABEL).color(accent))
                .child(text("· sample data").font(type_::LABEL).color(MUTED)),
        )
}

fn activity_chart(period: usize) -> El {
    let heights = if period == 0 {
        [64.0, 86.0, 75.0, 116.0, 94.0, 135.0, 105.0]
    } else {
        [92.0, 72.0, 124.0, 88.0, 140.0, 108.0, 126.0]
    };
    let days = ["M", "T", "W", "T", "F", "S", "S"];
    let mut bars = row().w_full().h(174.0).gap(12.0);
    for i in 0..7 {
        bars = bars.child(bar_column(days[i], heights[i], i));
    }
    col()
        .key("activity-chart")
        .grow(1.7)
        .min_w(0.0)
        .padding(20.0)
        .gap(15.0)
        .radius(18.0)
        .fill(PANEL)
        .border_gradient(1.0, BLUE.alpha(0.42), STROKE)
        .shadow(0.0, 24.0, BLUE.alpha(0.08))
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    col()
                        .gap(4.0)
                        .child(text("ACTIVITY SIGNAL").font(type_::LABEL).color(CYAN))
                        .child(text("Photo publishing trend").font(type_::BODY).color(WHITE)),
                )
                .child(
                    row()
                        .h(31.0)
                        .px(3.0)
                        .center_y()
                        .radius(9.0)
                        .fill(PANEL_HI)
                        .child(period_button("7 days", 0, period))
                        .child(period_button("30 days", 1, period)),
                ),
        )
        .child(bars)
        .child(
            row()
                .center_y()
                .justify_between()
                .child(text("PUBLISH EVENTS  ·  ILLUSTRATIVE").font(type_::LABEL).color(MUTED))
                .child(text("↗  +18.6%  ").font(type_::LABEL).color(MINT)),
        )
}

fn period_button(label: &'static str, value: usize, active: usize) -> El {
    let selected = active == value;
    row()
        .key(format!("period-{value}"))
        .h(26.0)
        .px(10.0)
        .center_y()
        .radius(7.0)
        .fill(if selected { CYAN.alpha(0.17) } else { Color::TRANSPARENT })
        .child(text(label).font(type_::LABEL).color(if selected { CYAN } else { MUTED }))
        .on_press(move |state: &mut State| state.period = value)
}

fn bar_column(day: &'static str, height: f32, index: usize) -> El {
    let (top, bottom) = match index % 3 {
        0 => (CYAN, BLUE),
        1 => (BLUE, VIOLET),
        _ => (VIOLET, MAGENTA),
    };
    col()
        .grow(1.0)
        .h(174.0)
        .justify_end()
        .gap(8.0)
        .child(
            el()
                .key(format!("bar-{index}"))
                .w_full()
                .h(height)
                .radius(7.0)
                .fill(bottom.alpha(0.18))
                .gradient(top.alpha(0.88), bottom)
                .shadow(0.0, 18.0, bottom.alpha(0.18)),
        )
        .child(text(day).font(type_::LABEL).color(MUTED)),
}

fn system_health() -> El {
    col()
        .key("system-health")
        .grow(1.0)
        .min_w(245.0)
        .padding(20.0)
        .gap(14.0)
        .radius(18.0)
        .fill(PANEL)
        .border_gradient(1.0, MINT.alpha(0.38), STROKE)
        .shadow(0.0, 22.0, MINT.alpha(0.07))
        .child(text("SYSTEM STATUS").font(type_::LABEL).color(MINT))
        .child(text("Everything in one place.").font(type_::BODY).color(WHITE))
        .child(health_row("Database", "Not connected", AMBER))
        .child(health_row("Authentication", "Not configured", AMBER))
        .child(health_row("Photo storage", "Private bucket planned", CYAN))
        .child(health_row("Audit history", "Preview only", VIOLET))
        .child(
            el()
                .h(1.0)
                .w_full()
                .fill(STROKE),
        )
        .child(text("Production readiness is not claimed.").font(type_::LABEL).color(MUTED)),
}

fn health_row(label: &'static str, value: &'static str, color: Color) -> El {
    row()
        .w_full()
        .center_y()
        .justify_between()
        .child(text(label).font(type_::LABEL).color(MUTED))
        .child(row().center_y().gap(6.0).child(status_dot(color)).child(text(value).font(type_::LABEL).color(WHITE))),
}

fn recent_activity() -> El {
    col()
        .key("recent-activity")
        .padding(20.0)
        .gap(13.0)
        .radius(18.0)
        .fill(PANEL)
        .border(1.0, STROKE)
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(col().gap(4.0).child(text("RECENT ACTIVITY").font(type_::LABEL).color(CYAN)).child(text("Workspace timeline").font(type_::BODY).color(WHITE)))
                .child(text("VIEW AUDIT TRAIL  →").font(type_::LABEL).color(VIOLET).on_press(|s: &mut State| s.page = 4)),
        )
        .child(activity_row("Gallery collection prepared", "Photo Library  ·  Local preview", "09:42", "PREVIEW", CYAN))
        .child(activity_row("Website content schema reviewed", "Content Studio  ·  Local preview", "Yesterday", "INFO", VIOLET))
        .child(activity_row("Security policy checklist drafted", "Access Control  ·  Local preview", "Mon", "SYSTEM", MINT)),
}

fn activity_row(title: &'static str, detail: &'static str, time: &'static str, tag: &'static str, color: Color) -> El {
    row()
        .w_full()
        .center_y()
        .gap(12.0)
        .padding(9.0)
        .radius(10.0)
        .fill(PANEL_HI.alpha(0.55))
        .child(status_dot(color))
        .child(
            col()
                .grow(1.0)
                .gap(3.0)
                .child(text(title).font(type_::LABEL).color(WHITE))
                .child(text(detail).font(type_::LABEL).color(MUTED)),
        )
        .child(chip(tag, color))
        .child(text(time).font(type_::LABEL).color(MUTED)),
}

fn gallery_page() -> El {
    col()
        .gap(20.0)
        .child(page_intro("MEDIA VAULT  /  02", "Photo library", "Organise approved school photography into clear, curated collections.", "＋  Upload photos"))
        .child(
            row()
                .gap(14.0)
                .child(metric_card("Published assets", "148", "Sample total", "▧", CYAN))
                .child(metric_card("Collections", "06", "Album structure", "▦", VIOLET))
                .child(metric_card("Recycle bin", "03", "Preview items", "⌑", MAGENTA)),
        )
        .child(
            row()
                .gap(14.0)
                .child(album_card("Campus life", "Everyday school moments", "42 PHOTOS", CYAN))
                .child(album_card("Learning spaces", "Classrooms and practical labs", "28 PHOTOS", BLUE))
                .child(album_card("Events & culture", "Celebrations and annual functions", "35 PHOTOS", MAGENTA)),
        )
        .child(
            row()
                .gap(14.0)
                .child(album_card("Sports & activity", "House events and team spirit", "19 PHOTOS", VIOLET))
                .child(album_card("Community", "School community and service", "14 PHOTOS", MINT))
                .child(album_card("Milestones", "Special days and achievements", "10 PHOTOS", AMBER)),
        )
        .child(text("Photo uploads, deletion, restoration and publishing are not enabled in this local UI preview.").font(type_::LABEL).color(MUTED)),
}

fn album_card(title: &'static str, detail: &'static str, count: &'static str, accent: Color) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .padding(13.0)
        .gap(11.0)
        .radius(17.0)
        .fill(PANEL)
        .border_gradient(1.0, accent.alpha(0.40), STROKE)
        .shadow(0.0, 20.0, accent.alpha(0.075))
        .child(
            el()
                .w_full()
                .h(116.0)
                .radius(12.0)
                .fill(accent.alpha(0.12))
                .radial_gradient([0.78, 0.18], 160.0, [(0.0, accent.alpha(0.42)), (1.0, PANEL.alpha(0.0))])
                .center()
                .child(text("◈").font(type_::TITLE).color(accent)),
        )
        .child(row().w_full().center_y().justify_between().child(text(title).font(type_::BODY).color(WHITE)).child(text(count).font(type_::LABEL).color(accent)))
        .child(text(detail).font(type_::LABEL).color(MUTED)),
}

fn content_page() -> El {
    col()
        .gap(20.0)
        .child(page_intro("CONTENT STUDIO  /  03", "Website content", "A controlled editing surface for approved plain-text website fields.", "＋  New draft"))
        .child(
            row()
                .gap(14.0)
                .child(metric_card("Allowlisted fields", "70", "Schema-defined", "◇", CYAN))
                .child(metric_card("Pending revisions", "02", "Sample records", "↻", VIOLET))
                .child(metric_card("Public changes", "—", "Not connected", "⌁", AMBER)),
        )
        .child(
            col()
                .padding(20.0)
                .gap(13.0)
                .radius(18.0)
                .fill(PANEL)
                .border(1.0, STROKE)
                .child(text("APPROVED CONTENT AREAS").font(type_::LABEL).color(CYAN))
                .child(content_field("School identity", "school.name", "St. Mary's Convent School", "READY IN SCHEMA", CYAN))
                .child(content_field("Principal information", "school.principal", "Principal profile and message", "READY IN SCHEMA", VIOLET))
                .child(content_field("Admissions information", "admissions.notice", "Admission notices and age criteria", "READY IN SCHEMA", MAGENTA))
                .child(content_field("Contact information", "contact.office", "Office phone, email and address", "READY IN SCHEMA", MINT))
                .child(content_field("School values", "school.values", "Justice & Truth", "READY IN SCHEMA", AMBER)),
        )
        .child(text("This screen does not write to the live website. Revision checks and server-side allowlist validation must be connected before editing real content.").font(type_::LABEL).color(MUTED)),
}

fn content_field(title: &'static str, key: &'static str, preview: &'static str, state: &'static str, accent: Color) -> El {
    row()
        .w_full()
        .center_y()
        .gap(12.0)
        .padding(12.0)
        .radius(12.0)
        .fill(PANEL_HI.alpha(0.62))
        .child(el().size(3.0, 40.0).radius(2.0).fill(accent))
        .child(
            col()
                .grow(1.0)
                .gap(3.0)
                .child(text(title).font(type_::BODY).color(WHITE))
                .child(text(key).font(type_::LABEL).color(accent))
                .child(text(preview).font(type_::LABEL).color(MUTED)),
        )
        .child(chip(state, accent)),
}

fn team_page() -> El {
    col()
        .gap(20.0)
        .child(page_intro("ACCESS CONTROL  /  04", "Team access", "A role-based workspace for designated God and Admin accounts.", "＋  Invite administrator"))
        .child(
            row()
                .gap(14.0)
                .child(metric_card("God account slots", "02", "Fixed super-admin roles", "♙", VIOLET))
                .child(metric_card("Admin capacity", "03", "Maximum active admins", "♧", CYAN))
                .child(metric_card("MFA policy", "TOTP", "Required by design", "⌑", MINT)),
        )
        .child(
            col()
                .padding(20.0)
                .gap(14.0)
                .radius(18.0)
                .fill(PANEL)
                .border(1.0, STROKE)
                .child(text("ROLE MODEL").font(type_::LABEL).color(CYAN))
                .child(team_role("God", "Two fixed account slots", "Invitations, role administration, recovery and full audit access.", VIOLET))
                .child(team_role("Admin", "Up to three active accounts", "Approved photo and allowlisted text operations; no team management.", CYAN))
                .child(team_role("Public visitor", "Read-only access", "Published content only through the public website bridge.", MINT)),
        )
        .child(text("No invitation or account mutation is sent from this preview. Production account creation must use the secured server-side invitation flow.").font(type_::LABEL).color(MUTED)),
}

fn team_role(role: &'static str, capacity: &'static str, detail: &'static str, accent: Color) -> El {
    row()
        .w_full()
        .gap(14.0)
        .center_y()
        .padding(13.0)
        .radius(12.0)
        .fill(PANEL_HI.alpha(0.62))
        .child(
            el()
                .size(42.0, 42.0)
                .radius(12.0)
                .fill(accent.alpha(0.15))
                .center()
                .child(text("◈").font(type_::BODY).color(accent)),
        )
        .child(
            col()
                .grow(1.0)
                .gap(3.0)
                .child(text(role).font(type_::BODY).color(WHITE))
                .child(text(capacity).font(type_::LABEL).color(accent))
                .child(text(detail).font(type_::LABEL).color(MUTED)),
        ),
}

fn audit_page() -> El {
    col()
        .gap(20.0)
        .child(page_intro("SECURITY LOG  /  05", "Audit trail", "A chronological view of important workspace activity and administrative events.", "Export log"))
        .child(
            row()
                .gap(14.0)
                .child(metric_card("Events today", "00", "Preview only", "≋", CYAN))
                .child(metric_card("High-risk events", "00", "No sample incidents", "⌁", MINT))
                .child(metric_card("Retention", "90 days", "Illustrative display", "◷", VIOLET)),
        )
        .child(
            col()
                .padding(20.0)
                .gap(13.0)
                .radius(18.0)
                .fill(PANEL)
                .border(1.0, STROKE)
                .child(text("EVENT STREAM").font(type_::LABEL).color(CYAN))
                .child(audit_event("Migration applied", "Database schema", "Production migration marked successful by operator.", "SYSTEM", VIOLET))
                .child(audit_event("Security controls reviewed", "Configuration review", "Baseline controls and backup preparation recorded.", "INFO", CYAN))
                .child(audit_event("Workspace initialised", "Application setup", "Local interface preview created; backend remains disconnected.", "PREVIEW", AMBER)),
        )
        .child(text("These are illustrative entries, not records read from the production audit table.").font(type_::LABEL).color(MUTED)),
}

fn audit_event(title: &'static str, category: &'static str, detail: &'static str, tag: &'static str, accent: Color) -> El {
    row()
        .w_full()
        .gap(12.0)
        .center_y()
        .padding(12.0)
        .radius(12.0)
        .fill(PANEL_HI.alpha(0.55))
        .child(status_dot(accent))
        .child(
            col()
                .grow(1.0)
                .gap(4.0)
                .child(text(title).font(type_::BODY).color(WHITE))
                .child(text(category).font(type_::LABEL).color(accent))
                .child(text(detail).font(type_::LABEL).color(MUTED)),
        )
        .child(chip(tag, accent)),
}

fn settings_page(s: &State) -> El {
    col()
        .gap(20.0)
        .child(page_intro("PREFERENCES  /  06", "Settings", "Local display preferences and security policy presentation.", "Save preferences"))
        .child(
            col()
                .padding(20.0)
                .gap(14.0)
                .radius(18.0)
                .fill(PANEL)
                .border(1.0, STROKE)
                .child(text("SECURITY DEFAULTS").font(type_::LABEL).color(CYAN))
                .child(toggle_row("Mandatory TOTP MFA", "Designed as a required second factor for every privileged user.", s.mfa_enabled, true))
                .child(toggle_row("Security notifications", "Show important account and configuration notices.", s.alerts_enabled, false)),
        )
        .child(
            col()
                .padding(20.0)
                .gap(12.0)
                .radius(18.0)
                .fill(PANEL)
                .border(1.0, STROKE)
                .child(text("VISUAL SYSTEM").font(type_::LABEL).color(VIOLET))
                .child(setting_line("Interface", "Rune native GPU-rendered UI"))
                .child(setting_line("Colour system", "Obsidian · Plasma cyan · Ultraviolet"))
                .child(setting_line("Motion", "Spring-driven transitions"))
                .child(setting_line("Cost target", "Open-source dependencies · no paid UI service")),
        )
        .child(text("Settings switches change local preview state only. They do not alter Supabase Auth or production security policy.").font(type_::LABEL).color(MUTED)),
}

fn toggle_row(title: &'static str, detail: &'static str, enabled: bool, is_mfa: bool) -> El {
    row()
        .w_full()
        .center_y()
        .gap(14.0)
        .padding(12.0)
        .radius(12.0)
        .fill(PANEL_HI.alpha(0.5))
        .child(
            col()
                .grow(1.0)
                .gap(4.0)
                .child(text(title).font(type_::BODY).color(WHITE))
                .child(text(detail).font(type_::LABEL).color(MUTED)),
        )
        .child(chip(if enabled { "ON" } else { "OFF" }, if enabled { MINT } else { MUTED }))
        .on_press(move |s: &mut State| {
            if is_mfa { s.mfa_enabled = !s.mfa_enabled; } else { s.alerts_enabled = !s.alerts_enabled; }
        })
}

fn setting_line(label: &'static str, value: &'static str) -> El {
    row()
        .w_full()
        .center_y()
        .justify_between()
        .padding(8.0)
        .child(text(label).font(type_::LABEL).color(MUTED))
        .child(text(value).font(type_::LABEL).color(WHITE)),
}

fn preview_notice() -> El {
    row()
        .w_full()
        .gap(10.0)
        .center_y()
        .padding(14.0)
        .radius(13.0)
        .fill(AMBER.alpha(0.10))
        .border(1.0, AMBER.alpha(0.38))
        .child(text("! ").font(type_::BODY).color(AMBER))
        .child(
            col()
                .grow(1.0)
                .gap(3.0)
                .child(text("Preview action only").font(type_::LABEL).color(WHITE))
                .child(text("This UI is not connected to Supabase. No school data has been changed.").font(type_::LABEL).color(MUTED)),
        )
        .child(text("DISMISS").font(type_::LABEL).color(AMBER).on_press(|s: &mut State| s.show_notice = false)),
}

fn status_dot(color: Color) -> El {
    el()
        .size(7.0, 7.0)
        .radius(4.0)
        .fill(color)
        .shadow(0.0, 12.0, color.alpha(0.55))
}

fn chip(label: &'static str, color: Color) -> El {
    row()
        .h(23.0)
        .px(8.0)
        .center_y()
        .radius(7.0)
        .fill(color.alpha(0.12))
        .border(1.0, color.alpha(0.24))
        .child(text(label).font(type_::LABEL).color(color)),
}

fn main() {
    rune::run(AppSpec {
        scenes: &[
            ("overview", |_| {}),
            ("gallery", |s| s.page = 1),
            ("content", |s| s.page = 2),
            ("team", |s| s.page = 3),
            ("audit", |s| s.page = 4),
            ("settings", |s| s.page = 5),
        ],
        ..AppSpec::new("VOID — Command Center", (1480.0, 960.0), State::default, view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    #[test]
    fn navigation_switches_to_the_selected_workspace() {
        let mut runtime = Runtime::new(State::default(), view, (1480.0, 960.0), Env::new(true, 1.0));
        runtime.frame(0.0);
        let (x, y) = runtime.find("nav-1").expect("gallery navigation item exists");
        runtime.pointer_down(x, y);
        runtime.pointer_up(x, y);
        runtime.frame(1.0 / 60.0);
        assert_eq!(runtime.state.page, 1);
    }

    #[test]
    fn period_control_changes_the_activity_chart_state() {
        let mut runtime = Runtime::new(State::default(), view, (1480.0, 960.0), Env::new(true, 1.0));
        runtime.frame(0.0);
        let (x, y) = runtime.find("period-1").expect("30-day period control exists");
        runtime.pointer_down(x, y);
        runtime.pointer_up(x, y);
        runtime.frame(1.0 / 60.0);
        assert_eq!(runtime.state.period, 1);
    }
}
