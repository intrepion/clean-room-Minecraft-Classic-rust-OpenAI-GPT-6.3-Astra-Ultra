use connectrpc::client::{ClientConfig, HttpClient};
use windkiln_server::{Server, api::*};

async fn host(server: Server) -> String {
    let socket = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .unwrap();
    let url = format!("http://{}", socket.local_addr().unwrap());
    tokio::spawn(async move {
        axum::serve(socket, server.router()).await.unwrap();
    });
    url
}

#[tokio::test]
async fn an_owner_invitation_can_only_be_claimed_once() {
    let server = Server::open(":memory:").unwrap();
    let ticket = server.owner_invitation().await.unwrap();
    let url = host(server).await;
    let client = GardenClient::new(
        HttpClient::plaintext(),
        ClientConfig::new(url.parse().unwrap()),
    );
    let claim = ClaimRequest {
        invitation: ticket,
        label: "Test laptop".into(),
        ..Default::default()
    };
    let result = client.claim(claim.clone()).await.unwrap().into_owned();
    assert_eq!(result.role, "owner");
    assert_eq!(result.token.len(), 64);
    assert_eq!(
        client.claim(claim).await.unwrap_err().code,
        connectrpc::ErrorCode::Unauthenticated
    );
}

fn client(url: &str, token: &str) -> GardenClient<HttpClient> {
    let config = ClientConfig::new(url.parse().unwrap())
        .with_default_header("authorization", format!("Bearer {token}"));
    GardenClient::new(HttpClient::plaintext_http2_only(), config)
}

async fn sign_in(url: &str, invitation: String) -> Session {
    client(url, "")
        .claim(ClaimRequest {
            invitation,
            label: "Test client".into(),
            ..Default::default()
        })
        .await
        .unwrap()
        .into_owned()
}

async fn invite(client: &GardenClient<HttpClient>, role: &str) -> String {
    client
        .invite(InviteRequest {
            role: role.into(),
            ..Default::default()
        })
        .await
        .unwrap()
        .into_owned()
        .invitation
}

async fn setup() -> (String, GardenClient<HttpClient>) {
    let server = Server::open(":memory:").unwrap();
    let ticket = server.owner_invitation().await.unwrap();
    let url = host(server).await;
    let owner = sign_in(&url, ticket).await;
    let admin = client(&url, &owner.token);
    (url, admin)
}

#[tokio::test]
async fn a_paired_device_can_be_revoked_without_ending_the_original_session() {
    use connectrpc::ErrorCode::*;
    let (url, admin) = setup().await;
    let session = sign_in(&url, invite(&admin, "builder").await).await;
    let builder = client(&url, &session.token);
    let new_device = sign_in(&url, invite(&builder, "device").await).await;
    assert_eq!(new_device.user_id, session.user_id);
    assert_ne!(new_device.device_id, session.device_id);
    let pair = client(&url, &new_device.token);
    let invite = InviteRequest {
        role: "moderator".into(),
        ..Default::default()
    };
    assert_eq!(
        pair.invite(invite.clone()).await.unwrap_err().code,
        PermissionDenied
    );
    builder
        .revoke(RevokeRequest {
            device_id: new_device.device_id,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(
        pair.invite(invite.clone()).await.unwrap_err().code,
        Unauthenticated
    );
    assert_eq!(
        builder.invite(invite).await.unwrap_err().code,
        PermissionDenied
    );
}

use windkiln_engine::Game;

fn save(world_id: &str, base_revision: i64, game: &Game) -> SaveRequest {
    SaveRequest {
        world_id: world_id.into(),
        base_revision,
        data: game.save(),
        ..Default::default()
    }
}

fn load(world_id: &str, revision: i64) -> LoadRequest {
    LoadRequest {
        world_id: world_id.into(),
        revision,
        ..Default::default()
    }
}

#[tokio::test]
async fn concurrent_saves_keep_both_revisions_and_reopen_after_restart() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("windkiln.db");
    let server = Server::open(&file).unwrap();
    let ticket = server.owner_invitation().await.unwrap();
    let url = host(server).await;
    let token = sign_in(&url, ticket).await.token;
    let admin = client(&url, &token);
    let original = Game::new(0);
    admin.save(save("ridge", 0, &original)).await.unwrap();
    let a = save("ridge", 1, &Game::new(1));
    let b = save("ridge", 1, &Game::new(2));
    let (r1, r2) = tokio::join!(admin.save(a), admin.save(b));
    let mut results = [r1.unwrap().into_owned(), r2.unwrap().into_owned()];
    results.sort_by_key(|r| r.forked);
    assert_eq!(results[0].world_id, "ridge");
    assert_eq!(results[0].revision, 2);
    assert!(results[1].forked);
    assert_ne!(results[1].world_id, "ridge");
    let fresh = host(Server::open(&file).unwrap()).await;
    let player = client(&fresh, &token);
    let recovered = player.load(load("ridge", 1)).await.unwrap().into_owned();
    assert_eq!(recovered.data, original.save());
    let mut seeds = Vec::new();
    for branch in results {
        let snapshot = player
            .load(load(&branch.world_id, 0))
            .await
            .unwrap()
            .into_owned();
        seeds.push(Game::load(&snapshot.data).unwrap().seed);
    }
    seeds.sort();
    assert_eq!(seeds, [1, 2]);
}

#[tokio::test]
async fn the_server_replays_a_mill_repair_before_awarding_a_score() {
    use connectrpc::ErrorCode::*;
    let (url, player) = setup().await;
    let board = || LeaderboardRequest {
        challenge: "mill-v1".into(),
        ..Default::default()
    };
    assert!(
        player
            .leaderboard(board())
            .await
            .unwrap()
            .into_owned()
            .top
            .is_empty()
    );
    let mut replay = Replay {
        challenge: "mill-v1".into(),
        ..Default::default()
    };
    for tick in 0..335 {
        let input = windkiln_engine::replay_input(tick);
        replay
            .frames
            .extend([(input.forward * 127.0) as u8, (input.right * 127.0) as u8]);
        for angle in [input.yaw, input.pitch] {
            replay
                .frames
                .extend(((angle * 4096.0) as i16).to_le_bytes());
        }
        replay.frames.push(0);
    }
    assert_eq!(
        player.submit(replay.clone()).await.unwrap_err().code,
        FailedPrecondition
    );
    replay.frames.extend([0, 0, 0, 0, 0, 0, 16]);
    let result = player.submit(replay.clone()).await.unwrap().into_owned();
    assert_eq!(result.elapsed_ticks, 336);
    assert_eq!(result.personal_best, 336);
    assert_eq!(result.group_best, 336);
    replay.frames.splice(0..0, [0; 7]);
    let slower = player.submit(replay.clone()).await.unwrap().into_owned();
    assert_eq!(slower.elapsed_ticks, 337);
    assert_eq!(slower.personal_best, 336);
    let guest = sign_in(&url, invite(&player, "visitor").await).await;
    let peer = client(&url, &guest.token);
    let view = peer.leaderboard(board()).await.unwrap().into_owned();
    assert_eq!(view.personal_best, 0);
    assert_eq!(view.group_best, 336);
    assert_eq!(view.top, [336]);
    peer.submit(replay.clone()).await.unwrap();
    let view = peer.leaderboard(board()).await.unwrap().into_owned();
    assert_eq!(view.personal_best, 337);
    assert_eq!(view.group_best, 336);
    assert_eq!(view.top, [336, 337]);
    assert_eq!(
        peer.leaderboard(LeaderboardRequest::default())
            .await
            .unwrap_err()
            .code,
        InvalidArgument
    );
    replay.frames.push(0);
    assert_eq!(
        player.submit(replay).await.unwrap_err().code,
        InvalidArgument
    );
}

#[tokio::test]
async fn operator_issued_ticket_and_public_json_endpoints_can_sync_only_valid_files() {
    use connectrpc::ErrorCode::*;
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("worlds.db");
    let created = std::process::Command::new(env!("CARGO_BIN_EXE_windkiln-server"))
        .env("WINDKILN_DB", &file)
        .arg("invite-owner")
        .output()
        .unwrap();
    assert!(created.status.success());
    let url = host(Server::open(file).unwrap()).await;
    let token = sign_in(
        &url,
        String::from_utf8(created.stdout)
            .unwrap()
            .trim()
            .to_string(),
    )
    .await
    .token;
    let admin = GardenClient::new(
        HttpClient::plaintext(),
        ClientConfig::new(url.parse().unwrap())
            .json()
            .with_default_header("authorization", format!("Bearer {token}")),
    );
    let data = Game::new(42);
    admin.save(save("my-world", 0, &data)).await.unwrap();
    let stranger = client(&url, "");
    assert_eq!(
        stranger.load(load("my-world", 0)).await.unwrap_err().code,
        Unauthenticated
    );
    let ticket = invite(&admin, "visitor").await;
    let visitor = client(&url, &sign_in(&url, ticket).await.token);
    assert_eq!(
        visitor
            .save(save("my-world", 1, &data))
            .await
            .unwrap_err()
            .code,
        PermissionDenied
    );
    let mut damaged = save("my-world", 1, &data);
    damaged.data.truncate(8);
    assert_eq!(admin.save(damaged).await.unwrap_err().code, InvalidArgument);
    assert_eq!(
        admin
            .save(save("my-world", 2, &data))
            .await
            .unwrap_err()
            .code,
        FailedPrecondition
    );
    assert_eq!(
        admin.load(load("../invalid", 0)).await.unwrap_err().code,
        InvalidArgument
    );
    let latest = visitor
        .load(load("my-world", 0))
        .await
        .unwrap()
        .into_owned();
    assert_eq!(latest.revision, 1);
    assert_eq!(latest.data, data.save());
}

fn join(world: &str, revision: i64) -> Command {
    Command {
        world_id: world.into(),
        revision,
        ..Default::default()
    }
}

#[tokio::test]
async fn two_open_players_exchange_authoritative_edits_and_can_undo_their_own() {
    use std::time::Duration;
    tokio::time::timeout(Duration::from_secs(10), async {
        let (url, owner) = setup().await;
        let mut scene = Game::new(42);
        scene.set_block(32, 29, 51, windkiln_engine::STONE);
        owner.save(save("mill", 0, &scene)).await.unwrap();
        let other = client(
            &url,
            &sign_in(&url, invite(&owner, "visitor").await).await.token,
        );
        let mut a = owner.play().await.unwrap();
        a.send(join("mill", 0)).await.unwrap();
        let initial = a
            .message::<Update>()
            .await
            .unwrap()
            .unwrap()
            .to_owned_message();
        assert_eq!(initial.kind, "join");
        assert_eq!(initial.data, scene.save());
        let mut b = other.play().await.unwrap();
        b.send(join("mill", 1)).await.unwrap();
        assert!(
            b.message::<Update>()
                .await
                .unwrap()
                .unwrap()
                .data()
                .is_empty()
        );
        let peer = b
            .message::<Update>()
            .await
            .unwrap()
            .unwrap()
            .to_owned_message();
        assert_eq!(peer.kind, "move");
        assert_eq!(peer.device_id, initial.device_id);
        assert_eq!(peer.pose.len(), 5);
        let click = Command {
            frame: vec![0, 0, 0, 0, 0, 0, 32],
            ..Default::default()
        };
        a.send(click.clone()).await.unwrap();
        let change = b
            .message::<Update>()
            .await
            .unwrap()
            .unwrap()
            .to_owned_message();
        assert_eq!(change.kind, "edit");
        assert_eq!(
            (change.x, change.y, change.z, change.block),
            (32, 29, 51, 0)
        );
        assert_eq!(change.revision, 2);
        a.send(Command {
            undo_revision: 2,
            ..Default::default()
        })
        .await
        .unwrap();
        let undone = b
            .message::<Update>()
            .await
            .unwrap()
            .unwrap()
            .to_owned_message();
        assert_eq!(undone.block, u32::from(windkiln_engine::STONE));
        assert_eq!(undone.revision, 3);
        b.send(click).await.unwrap();
        assert_eq!(
            b.message::<Update>().await.unwrap_err().code,
            connectrpc::ErrorCode::PermissionDenied
        );
        let restored = owner.load(load("mill", 0)).await.unwrap().into_owned();
        assert_eq!(restored.data, scene.save());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_live_session_cannot_receive_new_edits_after_its_device_is_revoked() {
    use connectrpc::ErrorCode::*;
    let (url, owner) = setup().await;
    owner.save(save("hills", 0, &Game::new(1))).await.unwrap();
    let invitee = sign_in(&url, invite(&owner, "builder").await).await;
    let other = client(&url, &invitee.token);
    let pending = invite(&other, "device").await;
    let mut live = other.play().await.unwrap();
    live.send(join("hills", 1)).await.unwrap();
    assert!(live.message::<Update>().await.unwrap().is_some());
    owner
        .revoke(RevokeRequest {
            device_id: invitee.device_id,
            ..Default::default()
        })
        .await
        .unwrap();
    let closed = tokio::time::timeout(std::time::Duration::from_secs(3), live.message::<Update>())
        .await
        .unwrap();
    assert_eq!(closed.unwrap_err().code, Unauthenticated);
    let claim = ClaimRequest {
        invitation: pending,
        label: "Other laptop".into(),
        ..Default::default()
    };
    assert_eq!(other.claim(claim).await.unwrap_err().code, Unauthenticated);
}

#[tokio::test]
async fn overwriting_a_world_invalidates_old_undo_even_if_the_value_matches() {
    use connectrpc::ErrorCode::*;
    let (_, owner) = setup().await;
    let mut scene = Game::new(42);
    scene.set_block(32, 29, 51, windkiln_engine::STONE);
    owner.save(save("bridge", 0, &scene)).await.unwrap();
    let mut live = owner.play().await.unwrap();
    live.send(join("bridge", 1)).await.unwrap();
    live.message::<Update>().await.unwrap().unwrap();
    live.send(Command {
        frame: vec![0, 0, 0, 0, 0, 0, 32],
        ..Default::default()
    })
    .await
    .unwrap();
    assert_eq!(
        live.message::<Update>().await.unwrap().unwrap().revision(),
        2
    );
    scene.set_block(32, 29, 51, 0);
    owner.save(save("bridge", 2, &scene)).await.unwrap();
    assert_eq!(live.message::<Update>().await.unwrap_err().code, Aborted);
    let mut reconnect = owner.play().await.unwrap();
    reconnect.send(join("bridge", 2)).await.unwrap();
    assert_eq!(
        reconnect
            .message::<Update>()
            .await
            .unwrap()
            .unwrap()
            .revision(),
        3
    );
    reconnect
        .send(Command {
            undo_revision: 2,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(
        reconnect.message::<Update>().await.unwrap_err().code,
        Aborted
    );
}

#[tokio::test]
async fn bad_commands_are_rejected_before_any_world_changes() {
    use connectrpc::ErrorCode::*;
    let (_, owner) = setup().await;
    let original = Game::new(12);
    owner.save(save("lake", 0, &original)).await.unwrap();
    for frame in [
        vec![0; 6],
        vec![0, 0, 0, 0, 0, 0, 0xff],
        vec![128, 0, 0, 0, 0, 0, 0],
        vec![0, 0, 0, 0, 0, 0, 48],
    ] {
        let mut stream = owner.play().await.unwrap();
        stream.send(join("lake", 1)).await.unwrap();
        stream.message::<Update>().await.unwrap().unwrap();
        stream
            .send(Command {
                frame,
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(
            stream.message::<Update>().await.unwrap_err().code,
            InvalidArgument
        );
    }
    assert_eq!(
        owner.load(load("lake", 0)).await.unwrap().view().data,
        original.save()
    );
}

#[tokio::test]
async fn voice_is_optional_and_only_active_participants_receive_a_scoped_grant() {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
    use connectrpc::ErrorCode::*;
    use hmac::{Hmac, KeyInit, Mac};
    use sha2::Sha256;
    let (_, admin) = setup().await;
    let voice = VoiceRequest {
        world_id: "hill".into(),
        ..Default::default()
    };
    assert_eq!(
        admin.voice(voice.clone()).await.unwrap_err().code,
        FailedPrecondition
    );

    // Ephemeral test configuration. No network connection to an SFU is needed.
    let secret = hex::encode(getrandom::u64().unwrap().to_le_bytes()).repeat(2);
    let server = Server::open(":memory:")
        .unwrap()
        .with_voice(
            "wss://rtc.example.test".into(),
            "test-key".into(),
            secret.clone(),
        )
        .unwrap();
    let ticket = server.owner_invitation().await.unwrap();
    let url = host(server).await;
    let session = sign_in(&url, ticket).await;
    let player = client(&url, &session.token);
    player.save(save("hill", 0, &Game::new(1))).await.unwrap();
    assert_eq!(
        player.voice(voice.clone()).await.unwrap_err().code,
        PermissionDenied
    );
    let mut stream = player.play().await.unwrap();
    stream.send(join("hill", 0)).await.unwrap();
    stream.message::<Update>().await.unwrap().unwrap();
    let token = player.voice(voice).await.unwrap().into_owned().token;
    let (message, signature) = token.rsplit_once('.').unwrap();
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(message.as_bytes());
    mac.verify_slice(&B64.decode(signature).unwrap()).unwrap();
    let claims: serde_json::Value =
        serde_json::from_slice(&B64.decode(message.split_once('.').unwrap().1).unwrap()).unwrap();
    assert_eq!(claims["sub"], session.device_id.to_string());
    assert_eq!(claims["video"]["canPublishData"], false);
    assert_eq!(
        claims["video"]["canPublishSources"],
        serde_json::json!(["microphone"])
    );
    assert_eq!(
        claims["exp"].as_u64().unwrap() - claims["nbf"].as_u64().unwrap(),
        120
    );
    let other = VoiceRequest {
        world_id: "other".into(),
        ..Default::default()
    };
    assert_eq!(
        player.voice(other).await.unwrap_err().code,
        PermissionDenied
    );
}

#[tokio::test]
async fn a_device_cannot_join_two_sessions_and_its_movement_is_in_the_roster() {
    use connectrpc::ErrorCode::*;
    let (url, owner) = setup().await;
    owner.save(save("arch", 0, &Game::new(42))).await.unwrap();
    let mut host = owner.play().await.unwrap();
    host.send(join("arch", 1)).await.unwrap();
    let pose = host
        .message::<Update>()
        .await
        .unwrap()
        .unwrap()
        .to_owned_message()
        .pose;
    let mut duplicate = owner.play().await.unwrap();
    duplicate.send(join("arch", 1)).await.unwrap();
    assert_eq!(
        duplicate.message::<Update>().await.unwrap_err().code,
        AlreadyExists
    );
    let guest = sign_in(&url, invite(&owner, "builder").await).await;
    let mut observer = client(&url, &guest.token).play().await.unwrap();
    observer.send(join("arch", 1)).await.unwrap();
    observer.message::<Update>().await.unwrap().unwrap();
    let roster = observer
        .message::<Update>()
        .await
        .unwrap()
        .unwrap()
        .to_owned_message();
    assert_eq!(pose, roster.pose);
    for _ in 0..2 {
        host.send(Command {
            frame: vec![127, 0, 0, 0, 0, 0, 0],
            ..Default::default()
        })
        .await
        .unwrap();
    }
    let moved = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        observer.message::<Update>(),
    )
    .await
    .unwrap()
    .unwrap()
    .unwrap()
    .to_owned_message();
    assert_eq!(moved.kind, "move");
    assert_ne!(moved.pose, pose);
    assert_eq!(moved.revision, 1);
    assert_eq!(
        owner.load(load("arch", 0)).await.unwrap().view().revision,
        1
    );
}

#[test]
fn voice_configuration_rejects_credentials_in_urls_and_insecure_remote_destinations() {
    let host = Server::open(":memory:").unwrap();
    let secret = hex::encode(getrandom::u64().unwrap().to_le_bytes()).repeat(2);
    for url in [
        "ws://example.org",
        "wss://user@example.org",
        "wss://rtc.test?key=other",
        "/bad",
    ] {
        assert!(
            host.clone()
                .with_voice(url.into(), "local".into(), secret.clone())
                .is_err()
        );
    }
    assert!(
        host.clone()
            .with_voice("wss://rtc.test".into(), "".into(), secret.clone())
            .is_err()
    );
    assert!(
        host.clone()
            .with_voice("wss://rtc.test".into(), "local".into(), secret[..5].into())
            .is_err()
    );
    assert!(
        host.with_voice("ws://127.0.0.1:7880".into(), "local".into(), secret)
            .is_ok()
    );
}

#[test]
fn the_operator_cli_rejects_ambiguous_origins_and_partial_voice_configuration() {
    let dir = tempfile::tempdir().unwrap();
    // Hold the listener to exercise preflight and exit through bind's
    // ordinary error path without a long-lived subprocess in the test.
    let occupied = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let launch = || {
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_windkiln-server"));
        cmd.env("WINDKILN_DB", dir.path().join("cli.db"))
            .env("WINDKILN_BIND", occupied.local_addr().unwrap().to_string())
            .env_remove("WINDKILN_ORIGIN")
            .env_remove("WINDKILN_LIVEKIT_URL")
            .env_remove("WINDKILN_LIVEKIT_KEY")
            .env_remove("WINDKILN_LIVEKIT_SECRET");
        cmd
    };
    for invalid in [
        "ws://bad.test",
        "http://host.test/path",
        "https://host.test/",
        "https://host.test?key=param",
    ] {
        let output = launch()
            .arg("serve")
            .env("WINDKILN_ORIGIN", invalid)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("single browser origin"));
    }
    let output = launch()
        .arg("serve")
        .env("WINDKILN_LIVEKIT_KEY", "test-key")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Set all three"));
    let secret = hex::encode(getrandom::u64().unwrap().to_le_bytes()).repeat(2);
    let output = launch()
        .arg("serve")
        .env("WINDKILN_ORIGIN", "https://allowed.test")
        .env("WINDKILN_LIVEKIT_KEY", "test-key")
        .env("WINDKILN_LIVEKIT_URL", "wss://rtc.example.test")
        .env("WINDKILN_LIVEKIT_SECRET", &secret)
        .output()
        .unwrap();
    assert!(!output.status.success());
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("AddrInUse"));
    assert!(!message.contains(&secret));
    assert!(output.stdout.is_empty());
    let plain = launch().arg("serve").output().unwrap();
    assert!(String::from_utf8_lossy(&plain.stderr).contains("AddrInUse"));
    assert!(!launch().arg("unknown").output().unwrap().status.success());
}

#[test]
fn opening_a_newer_schema_leaves_the_database_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("later.db");
    rusqlite::Connection::open(&file)
        .unwrap()
        .execute_batch("PRAGMA user_version=2")
        .unwrap();
    assert!(Server::open(&file).is_err());
    let db = rusqlite::Connection::open(&file).unwrap();
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        2
    );
}

#[tokio::test]
async fn an_explicit_browser_origin_serves_the_same_authenticated_rpc_contract() {
    use connectrpc::ErrorCode::*;
    let host = Server::open(":memory:").unwrap();
    let ticket = host.owner_invitation().await.unwrap();
    let origin = "https://garden.example";
    let app = host.router_with_origin(Some(origin.parse().unwrap()));
    let socket = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .unwrap();
    let url = format!("http://{}", socket.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(socket, app).await.unwrap() });
    let client = GardenClient::new(
        HttpClient::plaintext(),
        ClientConfig::new(url.parse().unwrap())
            .json()
            .with_default_header("origin", origin),
    );
    let mut claim = ClaimRequest {
        invitation: ticket,
        ..Default::default()
    };
    for label in ["", "Name\nControl", &"x".repeat(65)] {
        claim.label = label.into();
        assert_eq!(
            client.claim(claim.clone()).await.unwrap_err().code,
            InvalidArgument
        );
    }
    claim.label = "Browser".into();
    let result = client.claim(claim).await.unwrap();
    assert_eq!(result.view().role, "owner");
    assert_eq!(
        result.headers().get("access-control-allow-origin").unwrap(),
        origin
    );
}

#[tokio::test]
async fn replay_submission_rejects_wrong_versions_oversized_runs_and_forbidden_inputs() {
    let (_, player) = setup().await;
    for (challenge, frames) in [
        ("mill-v2", vec![0; 7]),
        ("mill-v1", vec![]),
        ("mill-v1", vec![0; 3601 * 7]),
        ("mill-v1", vec![0, 0, 0, 0, 0, 0, 32]),
        ("mill-v1", vec![0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 16]),
        ("mill-v1", vec![0, 128, 0, 0, 0, 0, 16]),
        ("mill-v1", vec![128, 0, 0, 0, 0, 0, 16]),
    ] {
        let replay = Replay {
            challenge: challenge.into(),
            frames,
            ..Default::default()
        };
        assert_eq!(
            player.submit(replay).await.unwrap_err().code,
            connectrpc::ErrorCode::InvalidArgument
        );
    }
}

#[tokio::test]
async fn sixteen_players_share_a_world_and_a_seventeenth_waits_for_a_slot() {
    use connectrpc::ErrorCode::*;
    use std::time::Duration;

    tokio::time::timeout(Duration::from_secs(30), async {
        let (url, owner) = setup().await;
        owner.save(save("garden", 0, &Game::new(42))).await.unwrap();
        let mut streams = vec![];
        let mut roster = std::collections::BTreeSet::new();
        for n in 0..16 {
            let role = if n == 15 { "visitor" } else { "builder" };
            let session = sign_in(&url, invite(&owner, role).await).await;
            let player = client(&url, &session.token);
            let mut stream = player.play().await.unwrap();
            stream.send(join("garden", 1)).await.unwrap();
            let welcome = stream
                .message::<Update>()
                .await
                .unwrap()
                .unwrap()
                .to_owned_message();
            assert_eq!(welcome.kind, "join");
            assert_eq!(welcome.device_id, session.device_id);
            assert!(roster.insert(welcome.device_id));
            streams.push(stream);
        }

        // Everyone sees the same set of 15 peers, whether they were
        // already present at join or arrived afterwards.
        for stream in &mut streams {
            let mut seen = std::collections::BTreeSet::new();
            for _ in 0..15 {
                let peer = stream
                    .message::<Update>()
                    .await
                    .unwrap()
                    .unwrap()
                    .to_owned_message();
                assert_eq!(peer.kind, "move");
                assert!(roster.contains(&peer.device_id));
                assert!(seen.insert(peer.device_id));
            }
        }

        let session = sign_in(&url, invite(&owner, "builder").await).await;
        let later = client(&url, &session.token);
        let mut excess = later.play().await.unwrap();
        excess.send(join("garden", 1)).await.unwrap();
        assert_eq!(
            excess.message::<Update>().await.unwrap_err().code,
            ResourceExhausted
        );

        // A visitor may move, but never edit. All builders see the same
        // position, followed by departure, with no new revision.
        let mut visitor = streams.pop().unwrap();
        for _ in 0..2 {
            visitor
                .send(Command {
                    frame: vec![127, 0, 0, 0, 0, 0, 0],
                    ..Default::default()
                })
                .await
                .unwrap();
        }
        let mut pose = None;
        for stream in &mut streams {
            let movement = stream
                .message::<Update>()
                .await
                .unwrap()
                .unwrap()
                .to_owned_message();
            assert_eq!(movement.kind, "move");
            assert_eq!(movement.revision, 1);
            assert_eq!(pose.get_or_insert(movement.pose.clone()), &movement.pose);
        }
        visitor
            .send(Command {
                frame: vec![0, 0, 0, 0, 0, 0, 32],
                ..Default::default()
            })
            .await
            .unwrap();
        assert_eq!(
            visitor.message::<Update>().await.unwrap_err().code,
            PermissionDenied
        );
        for stream in &mut streams {
            let departure = stream
                .message::<Update>()
                .await
                .unwrap()
                .unwrap()
                .to_owned_message();
            assert_eq!(departure.kind, "leave");
        }
        let mut replacement = later.play().await.unwrap();
        replacement.send(join("garden", 0)).await.unwrap();
        let welcome = replacement
            .message::<Update>()
            .await
            .unwrap()
            .unwrap()
            .to_owned_message();
        assert_eq!(welcome.kind, "join");
        assert_eq!(welcome.data, Game::new(42).save());
        assert_eq!(welcome.revision, 1);
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_restored_sqlite_snapshot_keeps_the_revision_history_and_is_an_independent_host() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("origin.db");
    let copy = folder.path().join("restored.db");
    let server = Server::open(&file).unwrap();
    let ticket = server.owner_invitation().await.unwrap();
    let url = host(server).await;
    let session = sign_in(&url, ticket).await;
    let owner = client(&url, &session.token);
    let first = Game::new(42);
    let second = Game::new(43);
    owner.save(save("kiln", 0, &first)).await.unwrap();
    owner.save(save("kiln", 1, &second)).await.unwrap();

    // Snapshot through SQLite so committed WAL pages are included.
    rusqlite::Connection::open(&file)
        .unwrap()
        .execute("VACUUM INTO ?", [copy.to_str().unwrap()])
        .unwrap();
    let restored = host(Server::open(&copy).unwrap()).await;
    let recovery = client(&restored, &session.token);
    assert_eq!(
        recovery.load(load("kiln", 1)).await.unwrap().view().data,
        first.save()
    );
    assert_eq!(
        recovery.load(load("kiln", 0)).await.unwrap().view().data,
        second.save()
    );

    recovery.save(save("kiln", 2, &first)).await.unwrap();
    let original = owner.load(load("kiln", 0)).await.unwrap().into_owned();
    assert_eq!(original.revision, 2);
    assert_eq!(original.data, second.save());
    assert_eq!(
        recovery
            .load(load("kiln", 0))
            .await
            .unwrap()
            .view()
            .revision,
        3
    );
}
