use storm_rs::components::{
    Canvas, CanvasEdge, CanvasNode, Gradient, Image, PresenceState, PresenceTransition,
    RevealTransition, Shadow,
};
use storm_rs::widgets::{BlinkDot, ShimmerText, StreamingText, TokenStream};

#[derive(Debug, Clone, PartialEq)]
struct BundleSnapshot {
    reveal_progress: f32,
    reveal_cycle: u32,
    gradient_phase: f32,
    gradient_cycle: u32,
    canvas_reveal: f32,
    canvas_cycle: u32,
    image_frame: usize,
    image_cycle: u32,
    blink_phase: f32,
    blink_cycle: u32,
    shimmer_phase: usize,
    shimmer_cycle: u32,
    stream_render: String,
    stream_cycle: u32,
    token_visible: usize,
    token_cycle: u32,
}

#[derive(Debug, Clone, PartialEq)]
struct Snapshot {
    presence_state: PresenceState,
    presence_elapsed: u64,
    reveal_progress: f32,
    gradient_phase: f32,
    shadow_phase: f32,
    canvas_reveal: f32,
    canvas_cycle: u32,
    image_frame: usize,
    image_cycle: u32,
    token_visible: usize,
    token_cycle: u32,
}

fn run_choreography(deltas: &[f32]) -> Snapshot {
    let mut presence = PresenceTransition::new("panel")
        .duration(100)
        .speed(1.0)
        .repeat(0)
        .present(false)
        .present(true);

    let mut reveal = RevealTransition::new("alpha beta gamma")
        .progress(0.0)
        .duration(100)
        .speed(1.0)
        .repeat(0);

    let mut gradient = Gradient::new("storm").phase(0.0).speed(1.0).repeat(0);

    let mut shadow = Shadow::new("shadow").phase(0.0).drift_speed(1.0).repeat(0);

    let mut canvas = Canvas::new(20, 6)
        .edge_reveal(0.0)
        .reveal_speed(1.0)
        .repeat(0)
        .with_node(CanvasNode::new("a", "A", 1, 1))
        .with_node(CanvasNode::new("b", "B", 10, 4))
        .with_edge(CanvasEdge::new("a", "b"));

    let mut image = Image::new("anim.gif").frames(4).speed(2.0).repeat(0);

    let mut tokens = TokenStream::new(vec!["one".into(), "two".into(), "three".into()])
        .speed(1.0)
        .repeat(0);

    for d in deltas {
        presence = presence.tick((*d * 100.0) as u64);
        reveal = reveal.tick_by(*d);
        gradient = gradient.tick(*d);
        shadow = shadow.tick(*d);
        canvas = canvas.tick_by(*d);
        image = image.tick_by(*d);
        tokens = tokens.tick_by(*d);
    }

    Snapshot {
        presence_state: presence.presence.state,
        presence_elapsed: presence.active_transition().elapsed_ms,
        reveal_progress: reveal.progress,
        gradient_phase: gradient.phase,
        shadow_phase: shadow.drift_phase,
        canvas_reveal: canvas.edge_reveal,
        canvas_cycle: canvas.cycle_index,
        image_frame: image.frame_index,
        image_cycle: image.cycle_index,
        token_visible: tokens.visible_tokens,
        token_cycle: tokens.cycle_index,
    }
}

#[test]
fn test_shared_tick_choreography_progresses_in_lockstep() {
    let s = run_choreography(&[0.5, 0.5]);

    assert_eq!(s.presence_state, PresenceState::Present);
    assert_eq!(s.presence_elapsed, 100);
    assert!((s.reveal_progress - 1.0).abs() < 0.001);
    assert!((s.gradient_phase - 1.0).abs() < 0.001);
    assert!((s.shadow_phase - 1.0).abs() < 0.001);
    assert!((s.canvas_reveal - 1.0).abs() < 0.001);
    assert_eq!(s.image_frame, 2);
    assert_eq!(s.token_visible, 2);
}

#[test]
fn test_shared_tick_choreography_is_deterministic() {
    let deltas = [0.25, 0.25, 0.25, 0.25];
    let a = run_choreography(&deltas);
    let b = run_choreography(&deltas);
    assert_eq!(a, b);
}

#[test]
fn test_shared_tick_choreography_yoyo_cycles_and_reversals() {
    let mut presence = PresenceTransition::new("panel")
        .duration(100)
        .speed(1.0)
        .repeat(2)
        .yoyo(true)
        .loop_presence(true)
        .present(false);

    let mut reveal = RevealTransition::new("alpha beta gamma")
        .progress(0.0)
        .duration(100)
        .speed(1.0)
        .repeat(2)
        .yoyo(true);

    let mut gradient = Gradient::new("storm")
        .phase(0.0)
        .speed(1.0)
        .repeat(2)
        .yoyo(true);

    let mut shadow = Shadow::new("shadow")
        .phase(0.0)
        .drift_speed(1.0)
        .repeat(2)
        .yoyo(true);

    let mut canvas = Canvas::new(20, 6)
        .edge_reveal(0.0)
        .reveal_speed(1.0)
        .repeat(2)
        .yoyo(true)
        .with_node(CanvasNode::new("a", "A", 1, 1))
        .with_node(CanvasNode::new("b", "B", 10, 4))
        .with_edge(CanvasEdge::new("a", "b"));

    let mut image = Image::new("anim.gif")
        .frames(4)
        .speed(4.0)
        .repeat(2)
        .yoyo(true);

    let mut tokens = TokenStream::new(vec!["one".into(), "two".into(), "three".into()])
        .speed(3.0)
        .repeat(2)
        .yoyo(true);

    presence = presence.tick(120);
    reveal = reveal.tick_by(1.2);
    gradient = gradient.tick(1.2);
    shadow = shadow.tick(1.2);
    canvas = canvas.tick_by(1.2);
    image = image.tick_by(1.2);
    tokens = tokens.tick_by(1.2);

    let gradient_after_first = gradient.phase;
    let shadow_after_first = shadow.drift_phase;
    let canvas_after_first = canvas.edge_reveal;

    presence = presence.tick(20);
    reveal = reveal.tick_by(0.2);
    gradient = gradient.tick(0.2);
    shadow = shadow.tick(0.2);
    canvas = canvas.tick_by(0.2);
    image = image.tick_by(0.2);
    tokens = tokens.tick_by(0.2);

    assert_eq!(presence.presence.cycle_index, 1);
    assert_eq!(presence.presence.state, PresenceState::Entering);
    assert_eq!(
        presence.active_transition().stage(),
        storm_rs::components::TransitionStage::EnterActive
    );

    assert_eq!(reveal.cycle_index, 1);
    assert_eq!(gradient.cycle_index, 1);
    assert_eq!(shadow.cycle_index, 1);
    assert_eq!(canvas.cycle_index, 1);
    assert!(image.cycle_index >= 1);
    assert!(tokens.cycle_index >= 1);

    assert!(gradient.phase <= gradient_after_first);
    assert!(shadow.drift_phase <= shadow_after_first);
    assert!(canvas.edge_reveal <= canvas_after_first);
    assert!(canvas.reverse);
    assert!(image.reverse);
    assert!(tokens.reverse);
}

#[test]
fn test_shared_tick_choreography_repeat_zero_stops_at_terminal_state() {
    let reveal = RevealTransition::new("alpha beta gamma")
        .progress(0.0)
        .duration(100)
        .repeat(0)
        .tick_by(2.0);

    let gradient = Gradient::new("storm")
        .phase(0.0)
        .speed(1.0)
        .repeat(0)
        .tick(2.0);

    let shadow = Shadow::new("shadow")
        .phase(0.0)
        .drift_speed(1.0)
        .repeat(0)
        .tick(2.0);

    let canvas = Canvas::new(20, 6)
        .edge_reveal(0.0)
        .reveal_speed(1.0)
        .repeat(0)
        .with_node(CanvasNode::new("a", "A", 1, 1))
        .with_node(CanvasNode::new("b", "B", 10, 4))
        .with_edge(CanvasEdge::new("a", "b"))
        .tick_by(2.0);

    let image = Image::new("anim.gif")
        .frames(4)
        .speed(4.0)
        .repeat(0)
        .yoyo(true)
        .tick_by(3.0);

    let tokens = TokenStream::new(vec!["one".into(), "two".into(), "three".into()])
        .speed(3.0)
        .repeat(0)
        .yoyo(true)
        .tick_by(2.0);

    assert_eq!(reveal.cycle_index, 0);
    assert!((reveal.progress - 1.0).abs() < 0.001);
    assert_eq!(gradient.cycle_index, 0);
    assert_eq!(gradient.phase, 1.0);
    assert_eq!(shadow.cycle_index, 0);
    assert_eq!(shadow.drift_phase, 1.0);
    assert_eq!(canvas.cycle_index, 0);
    assert_eq!(canvas.edge_reveal, 1.0);
    assert_eq!(image.cycle_index, 0);
    assert_eq!(image.frame_index, 3);
    assert!(!image.reverse);
    assert_eq!(tokens.cycle_index, 0);
    assert_eq!(tokens.visible_tokens, 3);
    assert!(!tokens.reverse);
}

#[test]
fn test_shared_tick_mixed_speed_relative_ordering() {
    let presence = PresenceTransition::new("panel")
        .duration(100)
        .speed(0.75)
        .repeat(0)
        .present(false)
        .present(true)
        .tick(40);

    let reveal = RevealTransition::new("alpha beta gamma")
        .progress(0.0)
        .duration(100)
        .speed(0.5)
        .repeat(0)
        .tick_by(0.4);

    let gradient = Gradient::new("storm")
        .phase(0.0)
        .speed(1.0)
        .repeat(0)
        .tick(0.4);

    let shadow = Shadow::new("shadow")
        .phase(0.0)
        .drift_speed(2.0)
        .repeat(0)
        .tick(0.4);

    let canvas = Canvas::new(20, 6)
        .edge_reveal(0.0)
        .reveal_speed(1.5)
        .repeat(0)
        .with_node(CanvasNode::new("a", "A", 1, 1))
        .with_node(CanvasNode::new("b", "B", 10, 4))
        .with_edge(CanvasEdge::new("a", "b"))
        .tick_by(0.4);

    let image = Image::new("anim.gif")
        .frames(6)
        .speed(3.0)
        .repeat(0)
        .tick_by(0.8);

    let tokens = TokenStream::new(vec![
        "one".into(),
        "two".into(),
        "three".into(),
        "four".into(),
    ])
    .speed(2.0)
    .repeat(0)
    .tick_by(0.8);

    // Relative ordering under same base timeline with mixed speed multipliers.
    assert!(reveal.progress < gradient.phase);
    assert!(gradient.phase < canvas.edge_reveal);
    assert!(canvas.edge_reveal <= shadow.drift_phase);

    // Discrete stream components should also advance proportionally.
    assert!(image.frame_index >= 2);
    assert!(tokens.visible_tokens >= 2);

    // Presence transition advances but should not complete at this speed.
    assert_eq!(presence.presence.state, PresenceState::Entering);
    assert!(presence.active_transition().elapsed_ms < 100);
}

#[test]
fn test_shared_tick_mixed_speed_is_deterministic() {
    let run = || {
        let presence = PresenceTransition::new("panel")
            .duration(120)
            .speed(1.25)
            .repeat(0)
            .present(false)
            .present(true)
            .tick(48);

        let reveal = RevealTransition::new("alpha beta gamma")
            .progress(0.0)
            .duration(120)
            .speed(0.75)
            .repeat(0)
            .tick_by(0.4);

        let gradient = Gradient::new("storm")
            .phase(0.0)
            .speed(1.1)
            .repeat(0)
            .tick(0.4);
        let shadow = Shadow::new("shadow")
            .phase(0.0)
            .drift_speed(1.6)
            .repeat(0)
            .tick(0.4);
        let canvas = Canvas::new(20, 6)
            .edge_reveal(0.0)
            .reveal_speed(1.3)
            .repeat(0)
            .with_node(CanvasNode::new("a", "A", 1, 1))
            .with_node(CanvasNode::new("b", "B", 10, 4))
            .with_edge(CanvasEdge::new("a", "b"))
            .tick_by(0.4);
        let image = Image::new("anim.gif")
            .frames(6)
            .speed(2.2)
            .repeat(0)
            .tick_by(0.9);
        let tokens = TokenStream::new(vec![
            "one".into(),
            "two".into(),
            "three".into(),
            "four".into(),
        ])
        .speed(1.7)
        .repeat(0)
        .tick_by(0.9);

        (
            presence.presence.state,
            presence.active_transition().elapsed_ms,
            reveal.progress,
            gradient.phase,
            shadow.drift_phase,
            canvas.edge_reveal,
            image.frame_index,
            tokens.visible_tokens,
        )
    };

    assert_eq!(run(), run());
}

#[test]
fn test_shared_tick_zero_delta_noop_across_components() {
    let presence = PresenceTransition::new("panel")
        .duration(100)
        .present(false)
        .present(true)
        .tick(0);

    let reveal = RevealTransition::new("alpha beta")
        .progress(0.25)
        .tick_by(0.0);
    let gradient = Gradient::new("storm").phase(0.3).tick(0.0);
    let shadow = Shadow::new("shadow").phase(0.4).tick(0.0);
    let canvas = Canvas::new(20, 6)
        .edge_reveal(0.2)
        .with_node(CanvasNode::new("a", "A", 1, 1))
        .with_node(CanvasNode::new("b", "B", 10, 4))
        .with_edge(CanvasEdge::new("a", "b"))
        .tick_by(0.0);
    let image = Image::new("anim.gif").frames(4).frame(2).tick_by(0.0);
    let tokens = TokenStream::new(vec!["one".into(), "two".into()])
        .visible_tokens(1)
        .tick_by(0.0);

    assert_eq!(presence.presence.state, PresenceState::Entering);
    assert_eq!(presence.active_transition().elapsed_ms, 0);
    assert!((reveal.progress - 0.25).abs() < 0.001);
    assert!((gradient.phase - 0.3).abs() < 0.001);
    assert!((shadow.drift_phase - 0.4).abs() < 0.001);
    assert!((canvas.edge_reveal - 0.2).abs() < 0.001);
    assert_eq!(image.frame_index, 2);
    assert_eq!(tokens.visible_tokens, 1);
}

#[test]
fn test_shared_tick_effect_widget_bundle_is_deterministic() {
    let run = || {
        let reveal = RevealTransition::new("alpha beta gamma")
            .progress(0.0)
            .duration(120)
            .speed(1.1)
            .repeat(1)
            .yoyo(true)
            .tick_by(0.6);

        let gradient = Gradient::new("storm")
            .phase(0.0)
            .speed(1.4)
            .repeat(1)
            .yoyo(true)
            .tick(0.6);

        let canvas = Canvas::new(16, 5)
            .edge_reveal(0.0)
            .reveal_speed(1.2)
            .repeat(1)
            .yoyo(true)
            .with_node(CanvasNode::new("a", "A", 1, 1))
            .with_node(CanvasNode::new("b", "B", 10, 3))
            .with_edge(CanvasEdge::new("a", "b"))
            .tick_by(0.6);

        let image = Image::new("anim.gif")
            .frames(5)
            .speed(1.7)
            .repeat(1)
            .yoyo(true)
            .tick_by(0.6);

        let blink = BlinkDot::new().speed(1.3).repeat(1).yoyo(true).tick_by(0.6);

        let shimmer = ShimmerText::new("storm")
            .speed(1.6)
            .repeat(1)
            .yoyo(true)
            .tick_by(0.6);

        let stream = StreamingText::new()
            .with_content("alpha beta")
            .start_empty()
            .speed(1.5)
            .repeat(1)
            .yoyo(true)
            .tick_by(0.6);

        let tokens = TokenStream::new(vec!["one".into(), "two".into(), "three".into()])
            .speed(1.8)
            .repeat(1)
            .yoyo(true)
            .tick_by(0.6);

        BundleSnapshot {
            reveal_progress: reveal.progress,
            reveal_cycle: reveal.cycle_index,
            gradient_phase: gradient.phase,
            gradient_cycle: gradient.cycle_index,
            canvas_reveal: canvas.edge_reveal,
            canvas_cycle: canvas.cycle_index,
            image_frame: image.frame_index,
            image_cycle: image.cycle_index,
            blink_phase: blink.phase,
            blink_cycle: blink.cycle_index,
            shimmer_phase: shimmer.phase,
            shimmer_cycle: shimmer.cycle_index,
            stream_render: stream.render(),
            stream_cycle: stream.cycle_index,
            token_visible: tokens.visible_tokens,
            token_cycle: tokens.cycle_index,
        }
    };

    assert_eq!(run(), run());
}

#[test]
fn test_shared_tick_effect_widget_mixed_speed_relative_progress() {
    let slow_reveal = RevealTransition::new("abcd")
        .progress(0.0)
        .duration(100)
        .speed(0.5)
        .tick_by(0.5);
    let fast_reveal = RevealTransition::new("abcd")
        .progress(0.0)
        .duration(100)
        .speed(1.5)
        .tick_by(0.5);

    let slow_blink = BlinkDot::new().speed(0.5).tick_by(0.5);
    let fast_blink = BlinkDot::new().speed(1.5).tick_by(0.5);

    let slow_stream = StreamingText::new()
        .with_content("hello world")
        .start_empty()
        .speed(0.5)
        .tick_by(0.5)
        .render();
    let fast_stream = StreamingText::new()
        .with_content("hello world")
        .start_empty()
        .speed(1.5)
        .tick_by(0.5)
        .render();

    let slow_tokens = TokenStream::new(vec!["one".into(), "two".into(), "three".into()])
        .speed(0.5)
        .tick_by(0.5);
    let fast_tokens = TokenStream::new(vec!["one".into(), "two".into(), "three".into()])
        .speed(1.5)
        .tick_by(0.5);

    assert!(fast_reveal.progress > slow_reveal.progress);
    assert!(fast_blink.phase >= slow_blink.phase);
    assert!(fast_stream.chars().count() >= slow_stream.chars().count());
    assert!(fast_tokens.visible_tokens >= slow_tokens.visible_tokens);
}
