//! Build-specific Windows identities prevent MeetAI sandbox state from overlapping Codex.

#[cfg(feature = "meetai-standalone-sandbox")]
pub const OFFLINE_USERNAME: &str = "MeetAISandboxOffline";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const OFFLINE_USERNAME: &str = "CodexSandboxOffline";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const ONLINE_USERNAME: &str = "MeetAISandboxOnline";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const ONLINE_USERNAME: &str = "CodexSandboxOnline";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const SANDBOX_USERS_GROUP: &str = "MeetAISandboxUsers";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const SANDBOX_USERS_GROUP: &str = "CodexSandboxUsers";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const SETUP_MUTEX_NAME: &str = r"Global\MeetAISandboxSetup";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const SETUP_MUTEX_NAME: &str = r"Global\CodexSandboxSetup";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const READ_ACL_MUTEX_NAME: &str = r"Local\MeetAISandboxReadAcl";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const READ_ACL_MUTEX_NAME: &str = r"Local\CodexSandboxReadAcl";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const PROVISIONING_PIPE_NAME: &str = r"\\.\pipe\Luoshu.MeetAISandbox";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const PROVISIONING_PIPE_NAME: &str = r"\\.\pipe\OpenAI.CodexSandbox";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const INSTALLATION_KEY: &str = r"SOFTWARE\Luoshu\MeetAI\WindowsSandbox";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const INSTALLATION_KEY: &str = r"SOFTWARE\OpenAI\Codex\WindowsSandboxService";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const REGISTERED_CORE_KEY: &str = r"SOFTWARE\Luoshu\MeetAI\WindowsSandbox\RegisteredCore";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const REGISTERED_CORE_KEY: &str = r"SOFTWARE\OpenAI\Codex\WindowsSandboxService\RegisteredCore";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const SANDBOX_DIRECTORY: &str = ".meetai-sandbox";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const SANDBOX_DIRECTORY: &str = ".sandbox";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const SANDBOX_BIN_DIRECTORY: &str = ".meetai-sandbox-bin";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const SANDBOX_BIN_DIRECTORY: &str = ".sandbox-bin";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const SANDBOX_SECRETS_DIRECTORY: &str = ".meetai-sandbox-secrets";
#[cfg(feature = "meetai-standalone-sandbox")]
pub const SETUP_ERROR_DIRECTORY: &str = ".meetai-sandbox";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const SETUP_ERROR_DIRECTORY: &str = ".sandbox";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const SANDBOX_SECRETS_DIRECTORY: &str = ".sandbox-secrets";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const HELPER_RESOURCE_DIRECTORY: &str = "meetai-sandbox-resources";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const HELPER_RESOURCE_DIRECTORY: &str = "codex-resources";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const RUNNER_PIPE_PREFIX: &str = r"\\.\pipe\meetai-runner-";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const RUNNER_PIPE_PREFIX: &str = r"\\.\pipe\codex-runner-";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const PRIVATE_DESKTOP_PREFIX: &str = "MeetAISandboxDesktop-";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const PRIVATE_DESKTOP_PREFIX: &str = "CodexSandboxDesktop-";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const OFFLINE_BLOCK_RULE_NAME: &str = "meetai_sandbox_offline_block_outbound";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const OFFLINE_BLOCK_RULE_NAME: &str = "codex_sandbox_offline_block_outbound";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const OFFLINE_BLOCK_INBOUND_RULE_NAME: &str = "meetai_sandbox_offline_block_inbound";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const OFFLINE_BLOCK_INBOUND_RULE_NAME: &str = "codex_sandbox_offline_block_inbound";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const OFFLINE_BLOCK_LOOPBACK_TCP_RULE_NAME: &str = "meetai_sandbox_offline_block_loopback_tcp";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const OFFLINE_BLOCK_LOOPBACK_TCP_RULE_NAME: &str = "codex_sandbox_offline_block_loopback_tcp";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const OFFLINE_BLOCK_LOOPBACK_UDP_RULE_NAME: &str = "meetai_sandbox_offline_block_loopback_udp";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const OFFLINE_BLOCK_LOOPBACK_UDP_RULE_NAME: &str = "codex_sandbox_offline_block_loopback_udp";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const OFFLINE_PROXY_ALLOW_RULE_NAME: &str = "meetai_sandbox_offline_allow_loopback_proxy";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const OFFLINE_PROXY_ALLOW_RULE_NAME: &str = "codex_sandbox_offline_allow_loopback_proxy";

#[cfg(feature = "meetai-standalone-sandbox")]
pub const OFFLINE_BLOCK_RULE_FRIENDLY: &str =
    "MeetAI Sandbox Offline - Block Non-Loopback Outbound";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const OFFLINE_BLOCK_RULE_FRIENDLY: &str = "Codex Sandbox Offline - Block Non-Loopback Outbound";
#[cfg(feature = "meetai-standalone-sandbox")]
pub const OFFLINE_BLOCK_INBOUND_RULE_FRIENDLY: &str =
    "MeetAI Sandbox Offline - Block Non-Loopback Inbound";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const OFFLINE_BLOCK_INBOUND_RULE_FRIENDLY: &str =
    "Codex Sandbox Offline - Block Non-Loopback Inbound";
#[cfg(feature = "meetai-standalone-sandbox")]
pub const OFFLINE_BLOCK_LOOPBACK_TCP_RULE_FRIENDLY: &str =
    "MeetAI Sandbox Offline - Block Loopback TCP (Except Proxy)";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const OFFLINE_BLOCK_LOOPBACK_TCP_RULE_FRIENDLY: &str =
    "Codex Sandbox Offline - Block Loopback TCP (Except Proxy)";
#[cfg(feature = "meetai-standalone-sandbox")]
pub const OFFLINE_BLOCK_LOOPBACK_UDP_RULE_FRIENDLY: &str =
    "MeetAI Sandbox Offline - Block Loopback UDP";
#[cfg(not(feature = "meetai-standalone-sandbox"))]
pub const OFFLINE_BLOCK_LOOPBACK_UDP_RULE_FRIENDLY: &str =
    "Codex Sandbox Offline - Block Loopback UDP";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_identity_is_separate_from_codex_installation() {
        if cfg!(feature = "meetai-standalone-sandbox") {
            assert_eq!(OFFLINE_USERNAME, "MeetAISandboxOffline");
            assert_eq!(ONLINE_USERNAME, "MeetAISandboxOnline");
            assert_eq!(SANDBOX_USERS_GROUP, "MeetAISandboxUsers");
            assert_ne!(
                INSTALLATION_KEY,
                r"SOFTWARE\OpenAI\Codex\WindowsSandboxService"
            );
            assert_ne!(
                REGISTERED_CORE_KEY,
                r"SOFTWARE\OpenAI\Codex\WindowsSandboxService\RegisteredCore"
            );
            assert_ne!(SANDBOX_DIRECTORY, ".sandbox");
            assert_ne!(
                OFFLINE_BLOCK_RULE_NAME,
                "codex_sandbox_offline_block_outbound"
            );
            assert_ne!(PROVISIONING_PIPE_NAME, r"\\.\pipe\OpenAI.CodexSandbox");
            assert_eq!(SANDBOX_BIN_DIRECTORY, ".meetai-sandbox-bin");
            assert_eq!(SANDBOX_SECRETS_DIRECTORY, ".meetai-sandbox-secrets");
        } else {
            assert_eq!(OFFLINE_USERNAME, "CodexSandboxOffline");
            assert_eq!(ONLINE_USERNAME, "CodexSandboxOnline");
            assert_eq!(SANDBOX_USERS_GROUP, "CodexSandboxUsers");
            assert_eq!(
                INSTALLATION_KEY,
                r"SOFTWARE\OpenAI\Codex\WindowsSandboxService"
            );
        }
    }
}
