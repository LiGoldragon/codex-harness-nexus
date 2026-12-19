use codex_harness_nexus::{
    AcceptedPublic, Codex, MetaConnection, PublicConnection, TranslatorLane,
};
use codex_harness_nexus_wire::matrix_file::MatrixFile;
use nexus_serving::{
    BootstrapReading, ConnectionServing, Listeners, Listening, MetaServing, NexusBootstrap,
};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let place = {
        let mut input = std::io::stdin().lock();
        let bootstrap = NexusBootstrap::read_bootstrap(&mut input)?;
        drop(input);
        nix::unistd::close(0)?;
        bootstrap
    };
    let admission = codex_harness_nexus_wire::ValidAdmission::try_from(&place.admission)
        .map_err(|message| format!("invalid Nexus bootstrap admission: {message}"))?;
    shared_translator::placement::validate_place_name(&place.place.place_name.0)?;
    shared_translator::placement::Preparable::prepare_for_start(&place.place)
        .map_err(|error| format!("place preparation failed: {error}"))?;
    // The Nexus does not start without its Matrix: the file in its place's
    // state directory, of this format, its Follow time and its Server time
    // above zero. A file of an earlier format, or with either time of zero
    // or less, is refused and left as it is; the place is given a new one by
    // the configuration tool.
    let matrix_file = MatrixFile::in_state(&shared_translator::placement::state_path(&place.place));
    let matrix = matrix_file
        .read()
        .map_err(|error| format!("Codex Harness Nexus has no Matrix to start from: {error}"))?;
    let listeners = Listeners::<codex_harness_nexus_wire::CodexHarnessNexus>::bind(
        &place.place,
        admission,
        place.peer_identity,
    )?;
    let codex = Codex::new(
        matrix,
        matrix_file,
        TranslatorLane::new(listeners.paths(), admission),
        admission,
    );
    // Before any input is answered, each socket a session is kept on is
    // asked which sessions are loaded: each is Up where Codex lists it
    // loaded, Down where it does not, and each that is Up is followed from
    // the offset kept. Neither socket is accepted on until then.
    codex.begin();
    // Both sockets' connections run on this runtime; the accepting stays on
    // threads of its own.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let listeners = Arc::new(listeners);

    let meta_listeners = Arc::clone(&listeners);
    let meta_codex = Arc::new(codex.clone());
    let meta_runtime = runtime.handle().clone();
    std::thread::spawn(move || loop {
        match meta_listeners.accept_meta() {
            Ok(stream) => {
                meta_runtime.spawn(MetaConnection::serve(
                    stream,
                    Arc::clone(&meta_codex),
                    meta_listeners.admission(),
                ));
            }
            Err(error) => {
                eprintln!("Codex Harness Nexus meta listener failed permanently: {error}");
                std::process::exit(1);
            }
        }
    });

    // The Matrix is read: the public socket opens, which its accepting waits
    // for.
    let public = listeners.stage_public()?;
    listeners.publish_public(public);
    let bounds = codex.bounds();
    loop {
        let accepted: AcceptedPublic = match listeners.accept_public(&codex) {
            Ok(accepted) => accepted,
            Err(error) => {
                return Err(format!(
                    "Codex Harness Nexus public listener failed permanently: {error}"
                )
                .into());
            }
        };
        runtime.spawn(PublicConnection::serve(
            accepted.stream,
            (),
            codex.clone(),
            Arc::clone(&bounds),
        ));
    }
}
