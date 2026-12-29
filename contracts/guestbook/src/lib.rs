use freenet_stdlib::prelude::*;

struct Contract;

#[contract]
impl ContractInterface for Contract {
    fn validate_state(
        _params: Parameters<'static>,
        state: State<'static>,
        _related: RelatedContracts<'static>,
    ) -> Result<ValidateResult, ContractError> {
        match std::str::from_utf8(state.as_ref()) {
            Ok(_) => Ok(ValidateResult::Valid),
            Err(_) => Ok(ValidateResult::Invalid),
        }
    }

    fn update_state(
        _params: Parameters<'static>,
        state: State<'static>,
        data: Vec<UpdateData<'static>>,
    ) -> Result<UpdateModification<'static>, ContractError> {
        let mut new = state.as_ref().to_vec();
        for d in data {
            match d {
                UpdateData::State(s) => new = s.as_ref().to_vec(),
                UpdateData::Delta(d) => new = d.as_ref().to_vec(),
                _ => {}
            }
        }
        std::str::from_utf8(&new).map_err(|_| ContractError::InvalidUpdate)?;
        Ok(UpdateModification::valid(new.into()))
    }

    fn summarize_state(
        _params: Parameters<'static>,
        state: State<'static>,
    ) -> Result<StateSummary<'static>, ContractError> {
        Ok(StateSummary::from(state.as_ref().to_vec()))
    }

    fn get_state_delta(
        _params: Parameters<'static>,
        state: State<'static>,
        _summary: StateSummary<'static>,
    ) -> Result<StateDelta<'static>, ContractError> {
        Ok(StateDelta::from(state.as_ref().to_vec()))
    }
}
