use super::{Analysis, Span, records::Mean, samples};
use ssr_i18n::replay as text;
use ssr_types::app::Language;

fn opt<T: ToString>(v: Option<T>) -> String {
    v.map_or_else(|| "-".to_owned(), |v| v.to_string())
}
fn flag(v: Option<bool>) -> String {
    opt(v.map(u8::from))
}
fn span(s: Span) -> String {
    format!("{}\t{}", s.offset, s.length)
}

// Budget at most 350 data lines, a heading and an omission notice per table,
// summary and caution. Keep both ends of long lists: a trailing record matters as much as
// a leading one, and a large group of static objects can precede the movers.
struct Report {
    lines: Vec<String>,
    language: Language,
}
impl Report {
    fn table(&mut self, title: &str, rows: impl IntoIterator<Item = String>, limit: usize) {
        self.lines.push(title.into());
        let rows: Vec<_> = rows.into_iter().collect();
        let omitted = rows.len().saturating_sub(limit);
        let mut rows = rows.into_iter();
        self.lines.extend(rows.by_ref().take(limit / 2));
        if omitted != 0 {
            self.lines.push(text::mat_omitted(self.language, omitted));
        }
        self.lines.extend(rows.skip(omitted));
    }
    fn finish(self) -> String {
        self.lines.join("\n")
    }
}

pub(super) fn render(a: &Analysis, lang: Language) -> String {
    let mut out = Report {
        language: lang,
        lines: vec![text::mat_summary(
            lang,
            a.frames,
            a.excluded_frames,
            a.content_bytes,
            a.silence_frames,
        )],
    };
    out.table(
        text::mat_groups_heading(lang),
        a.groups.iter().map(|g| {
            let s = g.signature;
            format!(
                "{}\t{}\t{}/{}/{}\t{}\t{}/{}\t{}",
                s.pc,
                s.payload_bytes,
                u8::from(s.start),
                u8::from(s.middle),
                u8::from(s.end),
                g.count,
                g.first,
                g.last,
                g.truehd_frames
            )
        }),
        12,
    );
    pcm_report(&mut out, &a.pcm);
    if a.truehd {
        out.lines.push(text::mat_truehd(lang).into());
        return out.finish();
    }
    if a.frames == 0 {
        return out.finish();
    }
    let names: Vec<_> = a
        .objects
        .iter()
        .enumerate()
        .map(|(i, o)| format!("{i}:{}", o.object.escape_debug()))
        .collect();
    out.table(
        text::mat_samples_heading(lang),
        a.objects.iter().zip(&names).map(|(o, name)| {
            let Some(best) = o.best() else {
                return format!("{name}\t{}", text::mat_missing(lang));
            };
            let first = best.chunks[0];
            let phases = o
                .observations
                .iter()
                .filter_map(|f| Some(format!("{}:{}", f.burst, f.chunks.first()?.phase)))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{name}\t{}\t{}\t{}\t{:?}/{:?}\t{}\t{}/{}\t{}\t{}/{}\t{}/{}\t{phases}",
                best.burst,
                first.offset,
                opt(o.offset_from_object_zero),
                first.encoding,
                first.order,
                first.step,
                opt(best.chunk_samples),
                opt(best.chunk_distance),
                best.samples,
                flag(best.chunks_continuous),
                flag(o.frames_continuous),
                opt(best.lag_samples),
                opt(o.burst_zero)
            )
        }),
        40,
    );
    let misses = a.objects.iter().zip(&names).filter_map(|(o, name)| {
        let m = o.near_miss.as_ref()?;
        let format = match (m.encoding, m.order) {
            (Some(e), Some(b)) => format!("{e:?}/{b:?}"),
            _ => "-".into(),
        };
        Some(format!(
            "{name}\t{}\t{}\t{}\t{format}\t{}\t{}\t{}\t{}\t{:.4e}\t{:.4}",
            m.burst,
            m.offset,
            m.step,
            m.matched,
            m.inspected,
            m.nonzero,
            m.in_band,
            m.mean_gain,
            m.cv
        ))
    });
    if a.objects.iter().any(|o| o.near_miss.is_some()) {
        out.table(text::mat_misses_heading(lang), misses, 10);
    }
    out.table(
        text::mat_runs_heading(lang),
        a.objects.iter().enumerate().flat_map(|(index, o)| {
            o.best().into_iter().flat_map(move |b| {
                b.chunks.iter().map(move |r| {
                    let formats = b
                        .runs
                        .iter()
                        .filter(|x| {
                            x.offset == r.offset
                                && x.step == r.step
                                && x.phase == r.phase
                                && x.samples == r.samples
                        })
                        .map(|x| format!("{:?}/{:?}", x.encoding, x.order))
                        .collect::<Vec<_>>()
                        .join(",");
                    format!(
                        "{index}\t{}\t{}\t{}\t{:?}/{:?}\t{}\t{}\t{formats}",
                        b.burst, r.offset, r.step, r.encoding, r.order, r.samples, r.phase
                    )
                })
            })
        }),
        12,
    );
    let format = |f: samples::Format| format!("{}\t{:?}/{:?}", f.0, f.1, f.2);
    out.table(
        text::mat_together_formats(lang),
        a.together.iter().flat_map(|t| {
            t.formats
                .iter()
                .map(|&(f, runs, all)| format!("{}\t{}\t{runs}\t{all}", t.burst, format(f)))
        }),
        8,
    );
    out.table(
        text::mat_together_runs(lang),
        a.together.iter().flat_map(|t| {
            t.runs.iter().map(|h| {
                format!(
                    "{}\t{}\t{}\t{}\t{}\t{}",
                    t.burst,
                    h.run.offset,
                    h.run.samples,
                    h.object,
                    h.sample,
                    u8::from(t.exact)
                )
            })
        }),
        18,
    );
    object_report(&mut out, a, &names);
    out.table(
        text::mat_gaps_heading(lang),
        a.uncovered.iter().map(|&s| span(s)),
        12,
    );
    out.table(
        text::mat_constant(lang),
        a.constants
            .iter()
            .map(|c| format!("{}\t{}", span(c.span), c.hex_prefix)),
        20,
    );
    out.table(
        text::mat_silence(lang),
        a.silence_only.iter().map(|&s| span(s)),
        10,
    );
    out.table(
        text::mat_fields_heading(lang),
        a.objects.iter().enumerate().flat_map(|(i, o)| {
            o.fields.chunk_by(|a, b| a.axis == b.axis).map(move |fits| {
                let row = fits
                    .iter()
                    .map(|f| {
                        format!(
                            "{}.{} {} {:.7} {:.8e} {:.8e}",
                            f.offset, f.bit, f.format, f.correlation, f.scale, f.intercept
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" | ");
                format!("{i}\t{}\t{row}", fits[0].axis)
            })
        }),
        12,
    );
    out.table(
        text::mat_varying(lang),
        a.residual.iter().map(|r| {
            let counter = opt(r.counter.map(|c| format!("{}:{}", c.order, c.delta)));
            format!(
                "{}\t{:.4}\t{counter}\t{}",
                span(r.span),
                r.entropy_bits_per_byte,
                u8::from(r.possible_checksum)
            )
        }),
        12,
    );
    out.lines.push(text::mat_caution(lang).into());
    out.finish()
}

fn object_report(out: &mut Report, a: &Analysis, names: &[String]) {
    let lang = out.language;
    let m = &a.metadata;
    let rec = &a.records;
    out.lines.push(text::mat_trial(
        lang,
        rec.recognized,
        m.sampled.len(),
        m.decoded.len(),
    ));
    let verdict = if m.confirmed {
        text::mat_trial_yes(lang)
    } else if m.sampled.len() < 3 {
        text::mat_trial_unknown(lang)
    } else if m.selected.is_empty() {
        text::mat_trial_no(lang)
    } else if m
        .matches
        .iter()
        .any(|v| v.r[0].is_some() && v.r[2].is_some())
    {
        text::mat_trial_mismatch(lang)
    } else {
        text::mat_trial_unknown(lang)
    };
    out.lines.push(verdict.into());
    if !m.groups.is_empty() {
        out.table(
            text::mat_candidates(lang),
            m.groups.iter().map(|g| {
                let key = g.key;
                format!(
                    "{:?}\t{}\t{}\t{}\t{}/{}\t{:?}\t{}",
                    key.syntax,
                    key.half,
                    key.bit,
                    key.count,
                    g.bursts.len(),
                    m.sampled.len(),
                    g.payloads,
                    u8::from(m.selected.contains(&key))
                )
            }),
            12,
        );
    }
    for half in 0..2 {
        if let Some(d) = m.decoded.iter().find(|d| d.key.half == half) {
            let info = &d.metadata;
            out.lines.push(text::mat_read_details(
                lang,
                half,
                d.key.bit,
                opt(info.version),
                opt(info.key_id),
                info.bits,
                info.protection_bytes[0],
                info.protection_bytes[1],
                info.beds,
                info.dynamic,
            ));
        }
    }
    if let (Some(d), Some([lo, hi]), Some([linear, cube])) = (m.delay, m.delay_range, m.rmse) {
        let mapping = if m.cube {
            text::mat_cube(lang)
        } else {
            text::mat_linear(lang)
        };
        out.lines.push(text::mat_delay(
            lang,
            d,
            lo,
            hi,
            format!("{linear:.6}/{cube:.6}"),
            mapping,
        ));
        let number = |n: Option<f64>| opt(n.map(|v| format!("{v:.5}")));
        out.table(
            text::mat_matches(lang),
            m.matches.iter().map(|row| {
                format!(
                    "{}\t{}\t{}\t{}\t{}",
                    row.index,
                    opt(row.probe.map(|i| &names[i])),
                    row.r.map(number).join(" "),
                    number(row.max_error),
                    row.observations
                )
            }),
            40,
        );
        out.table(
            text::mat_positions(lang),
            m.examples.iter().map(|e| {
                format!(
                    "{}/{}\t{}\t{}\t{:.4?}\t{:.4?}",
                    e.burst, e.half, e.index, e.probe, e.truth, e.read
                )
            }),
            10,
        );
    }
    let tracks = |[a, b]: &[Mean; 2]| {
        a.chunks != 0 && b.chunks != 0 && a.mean > 0. && (0.4..0.6).contains(&(b.mean / a.mean))
    };
    let location = match (tracks(&rec.levels), tracks(&m.gains)) {
        (true, true) => text::mat_volume_both(lang),
        (true, false) => text::mat_volume_pcm(lang),
        (false, true) => text::mat_volume_gain(lang),
        _ => text::mat_volume_unknown(lang),
    };
    let values = |v: &[Mean; 2]| {
        v.each_ref()
            .map(|x| opt((x.chunks > 0).then(|| format!("{:.5}", x.mean))))
            .join("/")
    };
    out.lines.push(text::mat_level(
        lang,
        values(&rec.levels),
        values(&m.gains),
        location,
    ));
    out.lines.push(if let Some(best) = rec.lfe.first() {
        text::mat_low(
            lang,
            format!("{:.6}", best.r),
            best.cutoff,
            best.lag,
            best.samples,
        )
    } else {
        text::mat_low_unknown(lang).into()
    });
    if !rec.stereo.is_empty() {
        out.table(
            text::mat_stereo(lang),
            rec.stereo
                .iter()
                .map(|&(i, n, total)| format!("{}\t{n}/{total}", names[i])),
            2,
        );
    }
    if rec.recognized > 0 {
        out.table(
            text::mat_patterns(lang),
            rec.patterns.iter().map(|p| {
                format!(
                    "{}\t{}\t{}\t{}\t{}\t{}",
                    u8::from(p.silent),
                    p.length,
                    p.frames,
                    p.count,
                    span(p.first),
                    p.masked
                )
            }),
            10,
        );
    } else {
        out.table(
            text::mat_silent_records(lang),
            a.silent_records.iter().flat_map(|s| {
                s.records.iter().map(|(at, hex)| {
                    format!(
                        "{}\t{}\t{}\t{}",
                        s.content_bytes,
                        s.frames,
                        span(*at),
                        hex.as_deref().unwrap_or("-")
                    )
                })
            }),
            10,
        );
    }
}

fn pcm_report(out: &mut Report, s: &super::pcm::Stats) {
    if s.starts == 0 {
        return;
    }
    let lang = out.language;
    out.lines.push(text::mat_pcm_summary(lang).into());
    out.lines.push(format!(
        "{} / {} / {} / {} / {}\t{} / {}\t{}",
        s.starts,
        s.parsed,
        s.first_check,
        s.decoded,
        s.skipped,
        s.metadata[0],
        s.metadata[1],
        opt(s.front_us.map(|[m, p]| format!("{m:.2} / {p:.2}")))
    ));
    out.table(
        text::mat_pcm_refused(lang),
        s.refused.iter().map(|(burst, bytes, why, hex, rest)| {
            format!("{burst}\t{bytes}\t{why}\t{hex}\t{rest}")
        }),
        8,
    );
    out.lines.push(text::mat_pcm_tags(lang).into());
    let counts = |map: &std::collections::BTreeMap<String, usize>| {
        map.iter()
            .map(|(k, n)| format!("{k}={n}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    out.lines.push(format!(
        "{}\t{}\t{}",
        counts(&s.tags),
        s.formats.iter().cloned().collect::<Vec<_>>().join(", "),
        counts(&s.updates)
    ));
    out.table(
        text::mat_pcm_objects(lang),
        s.objects.iter().enumerate().map(|(i, o)| {
            let [low, high] = o
                .degrees
                .map(|d| opt(d.map(|[m, p, x]| format!("{m:.2}/{p:.2}/{x:.2}"))));
            format!(
                "{i}:{}\t{}\t{}\t{}\t{low}\t{high}",
                o.name.escape_debug(),
                o.samples,
                opt(o.sign_agreement.map(|x| format!("{x:.6}"))),
                opt(o.rms.map(|x| format!("{x:.6}")))
            )
        }),
        64,
    );
    if !s.examples.is_empty() {
        out.table(
            text::mat_pcm_high(lang),
            s.examples
                .iter()
                .map(|(i, p, r)| format!("{i}\t{p:?}\t{r:?}")),
            10,
        );
    }
}
