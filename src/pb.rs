/*
 * errepi-rs - Rust bindings for Errepi Net microservices
 *
 * Copyright © 2023-2026 Errepi Net S.R.L.
 * Author: Valerio Faiuolo <valerio.faiuolo@errepinet.it>
 *
 * Licensed under the MIT License. See the LICENSE file for details.
 */

//! Prost-generated messages and clients for the service protos.
//!
//! Both protos declare `package protos` and define an `AppInfo` message.
//! They share the protobuf/wire package, while the generated Rust code is
//! compiled separately and exposed in distinct modules.

pub mod errepi_cron {
    tonic::include_proto!("errepi_cron");
}

pub mod errepi_regs {
    tonic::include_proto!("errepi_regs");
}

#[cfg(test)]
mod tests {
    #[test]
    fn generated_services_use_shared_proto_package() {
        assert_eq!(
            super::errepi_cron::cron_bridge_service_server::SERVICE_NAME,
            "protos.CronBridgeService"
        );
        assert_eq!(
            super::errepi_regs::generic_regs_service_server::SERVICE_NAME,
            "protos.GenericRegsService"
        );
    }
}
