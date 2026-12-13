// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Layout and leaf painting for the optional Mere workspace.
use super::{ConsultationCtx, appearance_view};

pub(super) fn sync(ctx: &mut ConsultationCtx<'_>) {
    let window_width = ctx.logical_size.0.round().max(1.0) as u32;
    let wide = window_width >= 900;
    let width = if wide { 420 } else { window_width };
    let height = if wide {
        (ctx.logical_size.1.round().max(1.0) as u32)
            .saturating_sub(42)
            .max(300)
    } else {
        300
    };
    if ctx.runner.state().mere.width != width
        || ctx.runner.state().mere.height != height
        || ctx.runner.state().mere.wide != wide
    {
        ctx.runner.update(|state| {
            state.mere.width = width;
            state.mere.height = height;
            state.mere.wide = wide;
            state.mere.view.lay_out(&state.mere.model, width, height);
        });
    }
    if ctx.runner.state().mere.open {
        let leaf = ctx
            .runner
            .state()
            .mere
            .view_of()
            .paint_leaf(|_| sprigging::ColorF {
                r: 0.20,
                g: 0.35,
                b: 0.50,
                a: 1.0,
            });
        ctx.leaves
            .insert(appearance_view::MERE_LEAF, Box::new(leaf));
    }
}
