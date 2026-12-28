use crate::setting::layer::SettingLayer;
use domain_driven_design_application::port::DrivenPort;
use std::error::Error;

pub trait SettingSource: DrivenPort {
    type SettingSourceError: Error;

    fn try_read_setting_layer(&self) -> Result<SettingLayer, Self::SettingSourceError>;
}
