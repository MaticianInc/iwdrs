use std::fmt::Display;

use strum::{EnumMessage, EnumString};
use thiserror::Error;

#[derive(Debug, EnumString, EnumMessage, Error)]
pub enum ScanError {
    #[strum(
        serialize = "net.connman.iwd.Busy",
        serialize = "net.connman.iwd.InProgress",
        message = "InProgress",
        detailed_message = "Operation already in progress"
    )]
    Busy,
    #[strum(
        serialize = "net.connman.iwd.Failed",
        message = "Failed",
        detailed_message = "Operation failed"
    )]
    Failed,
}

impl Display for ScanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get_detailed_message().unwrap())
    }
}

#[derive(Debug, EnumString, EnumMessage, Error)]
pub enum DisconnectError {
    #[strum(
        serialize = "net.connman.iwd.Busy",
        message = "InProgress",
        detailed_message = "Operation already in progress"
    )]
    Busy,
    #[strum(
        serialize = "net.connman.iwd.Failed",
        message = "Failed",
        detailed_message = "Operation failed"
    )]
    Failed,
    #[strum(
        serialize = "net.connman.iwd.NotConnected",
        message = "NotConnected",
        detailed_message = "Not connected"
    )]
    NotConnected,
}

impl Display for DisconnectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get_detailed_message().unwrap())
    }
}

#[derive(Debug, EnumString, EnumMessage, Error)]
pub enum StationDiagnosticsError {
    #[strum(
        serialize = "net.connman.iwd.Busy",
        message = "InProgress",
        detailed_message = "Operation already in progress"
    )]
    Busy,
    #[strum(
        serialize = "net.connman.iwd.Failed",
        message = "Failed",
        detailed_message = "Operation failed"
    )]
    Failed,
    #[strum(
        serialize = "net.connman.iwd.NotConnected",
        message = "NotConnected",
        detailed_message = "Not connected"
    )]
    NotConnected,
}

impl Display for StationDiagnosticsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get_detailed_message().unwrap())
    }
}

#[derive(Debug, EnumString, EnumMessage, Error)]
pub enum ConnectHiddenError {
    #[strum(
        serialize = "net.connman.iwd.InProgress",
        message = "InProgress",
        detailed_message = "Operation already in progress"
    )]
    InProgress,
    #[strum(
        serialize = "net.connman.iwd.Failed",
        message = "Failed",
        detailed_message = "Operation failed"
    )]
    Failed,
    #[strum(
        serialize = "net.connman.iwd.Aborted",
        message = "Aborted",
        detailed_message = "Operation aborted"
    )]
    Aborted,
    #[strum(
        serialize = "net.connman.iwd.InvalidArguments",
        message = "InvalidArguments",
        detailed_message = "Argument type is wrong"
    )]
    InvalidArguments,
    #[strum(
        serialize = "net.connman.iwd.InvalidFormat",
        message = "InvalidFormat",
        detailed_message = "Argument format is invalid"
    )]
    InvalidFormat,
    #[strum(
        serialize = "net.connman.iwd.NoAgent",
        message = "NoAgent",
        detailed_message = "No Agent registered"
    )]
    NoAgent,
    #[strum(
        serialize = "net.connman.iwd.NotConfigured",
        message = "NotConfigured",
        detailed_message = "Not configured"
    )]
    NotConfigured,
    #[strum(
        serialize = "net.connman.iwd.NotConnected",
        message = "NotConnected",
        detailed_message = "Not connected"
    )]
    NotConnected,
    #[strum(
        serialize = "net.connman.iwd.NotFound",
        message = "NotFound",
        detailed_message = "Object not found"
    )]
    NotFound,
    #[strum(
        serialize = "net.connman.iwd.NotSupported",
        message = "NotSupported",
        detailed_message = "Operation not supported"
    )]
    NotSupported,
    #[strum(
        serialize = "net.connman.iwd.ServiceSetOverlap",
        message = "ServiceSetOverlap",
        detailed_message = "Service set overlap"
    )]
    ServiceSetOverlap,
    #[strum(
        serialize = "net.connman.iwd.AlreadyProvisioned",
        message = "AlreadyProvisioned",
        detailed_message = "Already provisioned"
    )]
    AlreadyProvisioned,
    #[strum(
        serialize = "net.connman.iwd.NotHidden",
        message = "NotHidden",
        detailed_message = "Not hidden"
    )]
    NotHidden,
}

impl Display for ConnectHiddenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get_detailed_message().unwrap())
    }
}
