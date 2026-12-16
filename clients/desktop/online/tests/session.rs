use windkiln_desktop_online::Garden;

#[test]
fn invitations_only_travel_to_loopback_or_https_origins() {
    for url in [
        "http://example.test",
        "https://owner@example.test",
        "https://example.test/?x",
        "http://localhost.invalid",
    ] {
        assert!(Garden::new(url, "sky").is_err(), "{url}");
    }
    for url in [
        "http://127.0.0.1:8787",
        "http://[::1]:8787",
        "https://example.test",
    ] {
        assert!(Garden::new(url, "sky").is_ok(), "{url}");
    }
}

use connectrpc::client::{ClientConfig, HttpClient};
use windkiln_engine::{Game, STONE};
use windkiln_server::{
    Server,
    api::{ClaimRequest, GardenClient, InviteRequest, SaveRequest},
};

async fn host() -> (String, String, String) {
    let server = Server::open(":memory:").unwrap();
    let invitation = server.owner_invitation().await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        axum::serve(listener, server.router()).await.unwrap();
    });
    let origin = ClientConfig::new(url.parse().unwrap());
    let client = GardenClient::new(HttpClient::plaintext_http2_only(), origin.clone());
    let account = client
        .claim(ClaimRequest {
            invitation,
            label: "Fixture".into(),
            ..Default::default()
        })
        .await
        .unwrap()
        .into_owned();
    let admin = GardenClient::new(
        HttpClient::plaintext_http2_only(),
        origin.with_default_header("authorization", format!("Bearer {}", account.token)),
    );
    let mut world = Game::new(42);
    world.set_block(32, 29, 51, STONE);
    admin
        .save(SaveRequest {
            world_id: "mill".into(),
            data: world.save(),
            ..Default::default()
        })
        .await
        .unwrap();
    let invite = |role: &str| {
        admin.invite(InviteRequest {
            role: role.into(),
            ..Default::default()
        })
    };
    let player = invite("builder").await.unwrap().into_owned().invitation;
    let reader = invite("visitor").await.unwrap().into_owned().invitation;
    (url, player, reader)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn joining_claims_one_invitation_and_receives_the_authoritative_snapshot() {
    let (url, player, _) = host().await;
    let garden = Garden::new(&url, "mill").unwrap();
    let (session, world) = garden.join(player.clone()).unwrap();
    assert_eq!(session.revision(), 1);
    assert_eq!(world.block(32, 29, 51), STONE);
    assert!(!session.visitor());
    assert!(garden.join(player).is_err());
}

use std::time::{Duration, Instant};
use windkiln_desktop_online::Session;
use windkiln_engine::{AIR, Input};

fn wait_for(session: &mut Session, world: &mut Game, predicate: impl Fn(&Session) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        session.poll(world).unwrap();
        if predicate(session) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "stuck at revision {}",
            session.revision()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn builders_and_visitors_see_each_other_move_edit_undo_redo_and_leave() {
    let (url, player, reader) = host().await;
    let garden = Garden::new(&url, "mill").unwrap();
    let (mut builder, mut a) = garden.join(player).unwrap();
    let (mut visitor, mut b) = garden.join(reader).unwrap();
    assert!(visitor.visitor());
    wait_for(&mut builder, &mut a, |s| s.peers().count() == 1);
    wait_for(&mut visitor, &mut b, |s| s.peers().count() == 1);
    let at = visitor.peers().next().unwrap();
    let remove = Input {
        remove: true,
        ..Default::default()
    };
    visitor.tick(&mut b, remove).unwrap();
    builder.tick(&mut a, remove).unwrap();
    assert_eq!(a.block(32, 29, 51), STONE, "edits require acknowledgement");
    for (action, revision, block) in [
        (None, 2, AIR),
        (Some(true), 3, STONE),
        (Some(false), 4, AIR),
    ] {
        if let Some(undo) = action {
            builder
                .tick(
                    &mut a,
                    Input {
                        undo,
                        redo: !undo,
                        ..Default::default()
                    },
                )
                .unwrap();
        }
        wait_for(&mut builder, &mut a, |s| s.revision() == revision);
        wait_for(&mut visitor, &mut b, |s| s.revision() == revision);
        assert_eq!(a.block(32, 29, 51), block);
        assert_eq!(b.block(32, 29, 51), block);
    }
    for _ in 0..6 {
        builder
            .tick(
                &mut a,
                Input {
                    right: 1.,
                    ..Default::default()
                },
            )
            .unwrap();
    }
    wait_for(&mut visitor, &mut b, |s| {
        s.peers().next().unwrap()[0] > at[0]
    });
    drop(builder);
    wait_for(&mut visitor, &mut b, |s| s.peers().count() == 0);
}

#[test]
fn the_network_requires_an_explicit_origin_and_world_and_cannot_run_in_replays() {
    assert!(
        Garden::from_args(&["--seed", "42", "--ticks", "10"])
            .unwrap()
            .is_none()
    );
    let url = "http://127.0.0.1:8787";
    assert!(Garden::from_args(&["--server", url]).is_err());
    assert!(Garden::from_args(&["--world", "mill"]).is_err());
    assert!(Garden::from_args(&["--server", url, "--world", "mill", "--ticks", "600"]).is_err());
    assert!(
        Garden::from_args(&["--server", url, "--world", "mill"])
            .unwrap()
            .is_some()
    );
    assert!(
        Garden::from_args(&["--world", "mill", "--server", url])
            .unwrap()
            .is_some()
    );
}
