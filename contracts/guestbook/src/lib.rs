use freenet_stdlib::prelude::*;
use guestbook_common::GuestBook;

struct Contract;

#[contract]
impl ContractInterface for Contract {
    /// Accepts the state only if:
    /// - it parses as a `GuestBook`
    /// - the guestbook is valid (see `GuestBook::is_valid`)
    /// - its bytes are exactly the ones we would write for this guestbook
    fn validate_state(
        _params: Parameters<'static>,
        state: State<'static>,
        _related: RelatedContracts<'static>,
    ) -> Result<ValidateResult, ContractError> {
        match serde_json::from_slice::<GuestBook>(state.as_ref()) {
            Ok(guestbook)
                if guestbook.is_valid()
                    && serde_json::to_vec(&guestbook)
                        .is_ok_and(|bytes| bytes == state.as_ref()) =>
            {
                Ok(ValidateResult::Valid)
            }
            _ => Ok(ValidateResult::Invalid),
        }
    }

    /// Merges the incoming states and deltas into the current guestbook
    /// (see `GuestBook::merge`). Other kinds of updates are ignored.
    fn update_state(
        _params: Parameters<'static>,
        state: State<'static>,
        data: Vec<UpdateData<'static>>,
    ) -> Result<UpdateModification<'static>, ContractError> {
        let mut current_guestbook: GuestBook =
            serde_json::from_slice(state.as_ref()).map_err(|_| ContractError::InvalidUpdate)?;

        for d in data {
            match d {
                UpdateData::State(state) => {
                    let state_guestbook =
                        serde_json::from_slice(&state).map_err(|_| ContractError::InvalidState)?;
                    current_guestbook.merge(state_guestbook);
                }
                UpdateData::Delta(delta) => {
                    let delta_guestbook =
                        serde_json::from_slice(&delta).map_err(|_| ContractError::InvalidUpdate)?;
                    current_guestbook.merge(delta_guestbook);
                }
                _ => {}
            }
        }

        Ok(UpdateModification::valid(
            serde_json::to_vec(&current_guestbook)
                .map_err(|_| ContractError::InvalidUpdate)?
                .into(),
        ))
    }

    /// Summarizes the state for other peers, so they can work out what we are missing.
    /// The summary is currently the full state.
    fn summarize_state(
        _params: Parameters<'static>,
        state: State<'static>,
    ) -> Result<StateSummary<'static>, ContractError> {
        Ok(StateSummary::from(state.as_ref().to_vec()))
    }

    /// Compares our state with another peer's summary
    /// and returns the messages they are missing
    fn get_state_delta(
        _params: Parameters<'static>,
        state: State<'static>,
        summary: StateSummary<'static>,
    ) -> Result<StateDelta<'static>, ContractError> {
        // An empty summary means the peer has nothing yet
        // So send our state as the delta
        if summary.as_ref().is_empty() {
            return Ok(StateDelta::from(state.as_ref().to_vec()));
        }

        let our_guestbook: GuestBook =
            serde_json::from_slice(state.as_ref()).map_err(|_| ContractError::InvalidState)?;
        let their_guestbook: GuestBook =
            serde_json::from_slice(summary.as_ref()).map_err(|_| ContractError::InvalidState)?;

        let mut missing_messages = Vec::new();

        for message in our_guestbook.messages.into_iter() {
            if !their_guestbook.messages.contains(&message) {
                missing_messages.push(message);
            }
        }

        let delta = GuestBook {
            messages: missing_messages,
        };

        Ok(StateDelta::from(
            serde_json::to_vec(&delta).map_err(|_| ContractError::InvalidState)?,
        ))
    }
}
