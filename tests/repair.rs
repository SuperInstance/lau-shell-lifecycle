use lau_shell_lifecycle::*;

fn config(id: &str, parent: Option<&str>) -> ShellConfig {
    ShellConfig {
        id: id.into(),
        name: id.into(),
        shell_type: ShellType::Hermes,
        universe_path: "/u".into(),
        conservation_budget: 1.0,
        parent_id: parent.map(Into::into),
        max_children: 1,
        capabilities: vec![],
        model: None,
    }
}

fn run(n: &mut ShellNursery, id: &str, parent: Option<&str>) {
    let s = n.spawn(config(id, parent)).unwrap();
    s.lifecycle.transition(LifecycleEvent::Bootstrap).unwrap();
    s.lifecycle.transition(LifecycleEvent::Ready).unwrap();
}

#[test]
fn children_of_a_killed_shell_do_not_attach_to_its_successor() {
    let mut n = ShellNursery::new();
    run(&mut n, "p", None);
    run(&mut n, "c", Some("p"));
    n.kill("p", "x").unwrap();
    run(&mut n, "p", None);
    assert!(n.children_of("p").is_empty());
    assert_eq!(n.lineage("c"), ["c"]);
}

#[test]
fn killing_a_child_frees_its_slot() {
    let mut n = ShellNursery::new();
    run(&mut n, "p", None);
    run(&mut n, "c", Some("p"));
    n.kill("c", "x").unwrap();
    assert!(n.spawn(config("d", Some("p"))).is_ok());
}

#[test]
fn a_running_shell_can_time_out_and_heartbeat() {
    let mut n = ShellNursery::new();
    run(&mut n, "a", None);
    let lc = &mut n.get_mut("a").unwrap().lifecycle;
    lc.transition(LifecycleEvent::HeartbeatReceived).unwrap();
    lc.transition(LifecycleEvent::Timeout).unwrap();
    assert_eq!(lc.state, ShellState::Dead);
    assert!(lc.transition(LifecycleEvent::HeartbeatReceived).is_err());
}

#[test]
fn a_heartbeat_does_not_resume_a_suspended_shell() {
    let mut n = ShellNursery::new();
    run(&mut n, "a", None);
    let lc = &mut n.get_mut("a").unwrap().lifecycle;
    lc.transition(LifecycleEvent::Suspend { reason: "r".into() })
        .unwrap();
    lc.transition(LifecycleEvent::HeartbeatReceived).unwrap();
    assert_eq!(lc.state, ShellState::Suspended);
}

#[test]
fn a_parent_loop_in_loaded_data_ends() {
    let mut n = ShellNursery::new();
    run(&mut n, "a", None);
    n.get_mut("a").unwrap().config.parent_id = Some("a".into());
    assert_eq!(n.lineage("a"), ["a"]);
}
