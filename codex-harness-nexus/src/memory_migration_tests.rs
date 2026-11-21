use super::*;
use harness::FilePath;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use transport::{PlaceName, Runtime};

const FIRST_UUID: &str = "01a1fc39-854c-7721-8339-0495bf476131";
const SECOND_UUID: &str = "01a1fc39-854c-7721-8339-0495bf476132";

struct TemporaryPlace(PathBuf);

impl TemporaryPlace {
    fn create() -> Self {
        let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("codex-memory-{}-{time}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn place(&self) -> Place {
        let path = self.0.to_str().unwrap().to_owned();
        Place {
            place_name: PlaceName("trial".into()),
            runtime: Runtime(path.clone()),
            state: transport::State(path),
        }
    }
}

impl Drop for TemporaryPlace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn observed(id: &str) -> Observed {
    Observed {
        flow_id: FlowId(id.into()),
        state: State::Dry,
        tokens: Tokens(812),
        background_work_vector: Vec::new(),
    }
}

#[test]
fn opening_the_offset_archive_keeps_watches_and_configuration_under_full_ids() {
    let temporary = TemporaryPlace::create();
    let place = temporary.place();
    let predecessor = place.path::<CodexHarness>(Placed::Memory("0.1.0"));
    let previous = RecordsVersionZeroOne {
        observed_vector: vec![observed("5bf476"), observed("aabbcc")],
        watch_vector: vec![WatchVersionZeroOne {
            flow_id: FlowId("5bf476".into()),
            session: SessionId(FIRST_UUID.into()),
            rollout: Rollout::Located(FilePath("/trial/rollout.jsonl".into())),
            offset: Offset(812),
        }],
        row_count_option: Some(RowCount(128)),
        thread_database_option: Some(ThreadDatabase("/trial/threads.sqlite".into())),
        hook_name_vector: vec![HookName("SessionStart".into())],
    };
    previous.write_to(&mut File::create(&predecessor).unwrap()).unwrap();
    let original = std::fs::read(&predecessor).unwrap();

    let memory = MemoryProcess::open(&place).unwrap();
    let records = &memory.records;
    let [watch] = records.watch_vector.as_slice() else { panic!("expected one Watch") };
    assert_eq!(watch.flow_id, FlowId(FIRST_UUID.into()));
    assert_eq!(watch.read_from, ReadFrom::Offset(Offset(812)));
    assert_eq!(watch.rollout, Rollout::Located(FilePath("/trial/rollout.jsonl".into())));
    assert_eq!(records.observed_vector, vec![observed(FIRST_UUID)]);
    assert_eq!(records.row_count_option, previous.row_count_option);
    assert_eq!(records.thread_database_option, previous.thread_database_option);
    assert_eq!(records.hook_name_vector, previous.hook_name_vector);
    assert_eq!(std::fs::read(&predecessor).unwrap(), original);

    let committed = std::fs::read(&memory.file).unwrap();
    std::fs::remove_file(&predecessor).unwrap();
    assert_eq!(MemoryProcess::open(&place).unwrap().records.observed_vector, vec![observed(FIRST_UUID)]);
    assert_eq!(std::fs::read(&memory.file).unwrap(), committed);
}

#[test]
fn ambiguous_short_observation_is_left_for_a_hook_and_both_watches_survive() {
    let mut records = Records {
        observed_vector: vec![observed("5bf476")],
        watch_vector: [FIRST_UUID, SECOND_UUID].into_iter().map(|uuid| Watch {
            flow_id: FlowId("5bf476".into()),
            session_id: SessionId(uuid.into()),
            rollout: Rollout::Unlocated,
            read_from: ReadFrom::FileEnd,
        }).collect(),
        ..Records::default()
    };
    assert!(records.rekey_sessions());
    assert_eq!(records.watch_vector[0].flow_id, FlowId(FIRST_UUID.into()));
    assert_eq!(records.watch_vector[1].flow_id, FlowId(SECOND_UUID.into()));
    assert!(records.observed_vector.is_empty());
    assert!(!records.rekey_sessions());
}

#[test]
fn unreadable_current_memory_is_not_replaced_by_an_earlier_archive() {
    let temporary = TemporaryPlace::create();
    let place = temporary.place();
    let predecessor = place.path::<CodexHarness>(Placed::Memory("0.1.0"));
    let current = place.path::<CodexHarness>(Placed::Memory(VERSION));
    File::create(predecessor).unwrap();
    std::fs::write(&current, []).unwrap();
    assert_eq!(MemoryProcess::open(&place).err().unwrap().kind(), io::ErrorKind::UnexpectedEof);
    assert_eq!(std::fs::metadata(current).unwrap().len(), 0);
}
