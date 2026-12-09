// The sidebar's two review sections, above the Inbox (Seth asked, 3 Dec
// 2026). "Review requests" lists the open pull requests GitHub is waiting on
// the signed-in gh account to review, each with how long it has waited.
// "Your reviewed PRs" lists that account's own open PRs a person has
// reviewed, which wait on it to fix or merge, each with the verdict and how
// long ago it came. The runner's `github.reviewRequests` gives both
// (docs/protocol/panels.md, "Review requests"); what a row says is
// threadbear_core::pull_requests' `ReviewRequest` and `ReviewedPr`. A click
// opens the PR as a link from Highlights does: its tab in the side pane with
// the PR panel preference, else the browser.
use crate::app::Threadbear;
use crate::sidebar::{icon, tipped, Palette, CORNER, LEADING, TILE, TRAILING};
use crate::style::px;
use crate::{call, now_ms, style};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;
use serde_json::json;
#[cfg(feature = "automation")]
use serde_json::Value;
use threadbear_core::pull_requests::{ReviewRequest, ReviewVerdict, ReviewedPr};

/// The sections' keys among the folded headings (`Threadbear::folded`,
/// saved as `collapsedSections`).
pub(crate) const REQUESTS_KEY: &str = "reviews";
pub(crate) const REVIEWED_KEY: &str = "reviewed";

/// How often the lists are read again while the app runs. The runner keeps
/// its answer a minute, so this is at most one GitHub call every three.
pub(crate) const POLL_INTERVAL: std::time::Duration = std::time::Duration::from_secs(180);

#[derive(Default)]
pub(crate) struct ReviewRequests {
    /// PRs waiting on Mike's review, longest waiting first, as the runner
    /// sends them.
    pub(crate) list: Vec<ReviewRequest>,
    /// Mike's own PRs with a review to act on, longest waiting first.
    pub(crate) reviewed: Vec<ReviewedPr>,
    /// A `github.reviewRequests` is on its way, so a second isn't sent.
    loading: bool,
}

/// One row of either section, as `render_review_row` draws it.
struct ReviewRow {
    url: String,
    title: String,
    /// The second line: repo, number, and the author or the verdict.
    place: String,
    /// "3d", at the second line's end.
    waited: String,
    waited_colour: Hsla,
    tip: String,
    symbol: &'static str,
    symbol_colour: Hsla,
}

impl Threadbear {
    /// Reads the list: at connect, every `POLL_INTERVAL` (the sidebar's tick),
    /// and after a PR tab's button lands (an approval takes its PR off).
    /// A failed read keeps the rows it had: a runner from before this
    /// answers "no such method" and the section never shows, and a
    /// GitHub hiccup shouldn't blank a list that was right a minute ago.
    pub(crate) fn load_review_requests(&mut self, cx: &mut Context<Self>) {
        if !self.connected() || std::mem::replace(&mut self.review_requests.loading, true) {
            return;
        }
        let client = self.client.clone();
        cx.spawn(async move |this, cx| {
            let answer = call(client, "github.reviewRequests", json!({})).await;
            this.update(cx, |this, cx| {
                this.review_requests.loading = false;
                if let Ok(v) = answer {
                    let list = ReviewRequest::decode_list(&v["requests"]);
                    // A runner from before `reviewed` sends none.
                    let reviewed = ReviewedPr::decode_list(&v["reviewed"]);
                    let lists = &mut this.review_requests;
                    if list != lists.list || reviewed != lists.reviewed {
                        lists.list = list;
                        lists.reviewed = reviewed;
                        this.notify_threads_panel(cx);
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// Both sections as `render_sidebar` places them just above the Inbox
    /// heading: each a heading, then a row a PR unless it's folded, each
    /// with its key for the row motion. A section with no PRs is left out,
    /// and both are while searching (the search is of threads).
    pub(crate) fn render_review_requests(
        &mut self,
        searching: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Vec<(String, AnyElement)> {
        if searching {
            return Vec::new();
        }
        let now = now_ms();
        let (faint, secondary) = (p.faint, p.secondary);
        let (green, orange) = (style::tick_green(cx), style::needs_you_text(cx));
        let requests: Vec<ReviewRow> = self
            .review_requests
            .list
            .iter()
            .map(|r| ReviewRow {
                url: r.url.clone(),
                title: r.title_shown(),
                place: r.place(),
                waited: r.waited(now),
                waited_colour: if r.late(now) { orange } else { faint },
                tip: r.tip(now),
                symbol: "arrow.triangle.pull",
                symbol_colour: if r.draft { secondary } else { green },
            })
            .collect();
        let reviewed: Vec<ReviewRow> = self
            .review_requests
            .reviewed
            .iter()
            .map(|r| {
                let (symbol, symbol_colour) = match r.verdict {
                    ReviewVerdict::Changes => ("pencil", orange),
                    ReviewVerdict::Approved => ("arrow.triangle.merge", green),
                    ReviewVerdict::Commented => ("bubble.left", secondary),
                };
                ReviewRow {
                    url: r.url.clone(),
                    title: r.title_shown(),
                    place: r.place(),
                    waited: r.waited(now),
                    waited_colour: faint,
                    tip: r.tip(now),
                    symbol,
                    symbol_colour,
                }
            })
            .collect();
        let mut out = Vec::new();
        self.render_review_section(
            REQUESTS_KEY,
            "Review requests",
            "arrow.triangle.pull",
            requests,
            p,
            cx,
            &mut out,
        );
        self.render_review_section(
            REVIEWED_KEY,
            "Your reviewed PRs",
            "checkmark",
            reviewed,
            p,
            cx,
            &mut out,
        );
        out
    }

    /// One section's heading and, unless `key` is folded, its rows, pushed
    /// onto `out`. Nothing for a section with no rows.
    #[expect(
        clippy::too_many_arguments,
        reason = "the heading's key, title and symbol, the rows, and the three every sidebar drawing function takes"
    )]
    fn render_review_section(
        &mut self,
        key: &'static str,
        title: &'static str,
        symbol: &'static str,
        rows: Vec<ReviewRow>,
        p: &Palette,
        cx: &mut Context<Self>,
        out: &mut Vec<(String, AnyElement)>,
    ) {
        if rows.is_empty() {
            return;
        }
        let folded = self.folded.contains(key);
        let heading = self.section_heading(
            key,
            title,
            symbol,
            rows.len(),
            folded,
            true,
            None,
            p,
            move |this, cx| {
                if !this.folded.remove(key) {
                    this.folded.insert(key);
                }
                this.sidebar_settings_changed(cx);
            },
            cx,
        );
        out.push((format!("heading:{key}"), heading));
        if !folded {
            for row in rows {
                // A PR can be in both sections only by a quirk of GitHub's
                // search, but the two rows still need their own keys.
                out.push((
                    format!("{key}:{}", row.url),
                    self.render_review_row(key, row, p, cx),
                ));
            }
        }
    }

    /// One PR: a tile with the row's symbol, its title, and under it the
    /// repo, number and author or verdict, with how long it has waited at
    /// the line's end.
    fn render_review_row(
        &mut self,
        key: &'static str,
        row: ReviewRow,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (hover, fg, secondary) = (p.hover, p.fg, p.secondary);
        let url = row.url.clone();
        let meta = px(style::size::SIDEBAR_META + 1.);
        tipped!(
            h_flex()
                .items_center()
                .gap(px(10.))
                .py(px(crate::sidebar::row_pad()))
                .pl(px(LEADING))
                .pr(px(TRAILING))
                .rounded(px(CORNER))
                .hover(move |s| s.bg(hover)),
            ElementId::Name(format!("{key}-{}", row.url).into()),
            row.tip,
            Role::ListItem
        )
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.open_review_request(&url, cx);
        }))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(TILE))
                .rounded(px(7.))
                .bg(p.tile_empty)
                .child(icon(row.symbol, 14., row.symbol_colour)),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(px(if style::compact() { 1. } else { 3. }))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(px(style::size::SIDEBAR_TITLE))
                        .line_height(px(17.))
                        .text_color(fg)
                        .child(row.title),
                )
                .child(
                    h_flex()
                        .items_baseline()
                        .gap(px(6.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(meta)
                                .line_height(px(15.))
                                .text_color(secondary)
                                .child(row.place),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(style::size::SIDEBAR_META))
                                .line_height(px(15.))
                                .text_color(row.waited_colour)
                                .child(row.waited),
                        ),
                ),
        )
        .into_any_element()
    }

    /// A row clicked. `SidePane::follow_link` reads this app (the open
    /// thread, the PR panel preference), which it can't while this click's
    /// listener is still updating it, so it runs once the listener returns.
    fn open_review_request(&mut self, url: &str, cx: &mut Context<Self>) {
        crate::activity::menu_chosen(Some("Review requests > open".into()), None);
        let (side, url) = (self.side.clone(), url.to_owned());
        cx.defer(move |cx| side.update(cx, |side, cx| side.follow_link(&url, cx)));
    }

    /// Both sections for `sidebar_dump`, as drawn: scripts and specs read it.
    #[cfg(feature = "automation")]
    pub(crate) fn review_requests_dump(&self) -> Value {
        let now = now_ms();
        let rows: Vec<Value> = self
            .review_requests
            .list
            .iter()
            .map(|r| json!({ "url": r.url, "title": r.title_shown(), "place": r.place(), "waited": r.waited(now), "late": r.late(now), "draft": r.draft }))
            .collect();
        let reviewed: Vec<Value> = self
            .review_requests
            .reviewed
            .iter()
            .map(|r| json!({ "url": r.url, "title": r.title_shown(), "place": r.place(), "waited": r.waited(now), "draft": r.draft }))
            .collect();
        json!({ "folded": self.folded.contains(REQUESTS_KEY), "rows": rows, "reviewedFolded": self.folded.contains(REVIEWED_KEY), "reviewed": reviewed })
    }
}
