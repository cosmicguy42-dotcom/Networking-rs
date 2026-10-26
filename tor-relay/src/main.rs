#[cfg(feature = "pt-client")]
use arti_client::config::{TorClientConfig, BridgeConfigBuilder, CfgPath};
use arti_client::config::pt::TransportConfigBuilder;

use anyhow::Result;
use tokio::io::AsyncWriteExt;

#[tokio::main]
async fn main() -> Result<()> {

    const BRIDGE1_LINE : &str = "Bridge obfs4 185.117.73.71:31337 E315A7F8A5E2C1B4819D09D79C5A627D65C182AB cert=6A8hJlnBlk8wNW7PolPyT+i2RBsVLSrE8OS5ikV2d7tyHq0e3bO6coI6kAjRkJNtzZAmJA iat-mode=0";
    let bridge_1: BridgeConfigBuilder = BRIDGE1_LINE.parse()?;

    builder.bridges().bridges().push(bridge_1);

    let mut bridge2_builder = BridgeConfigBuilder::default();
    
    bridge2_builder
        .transport("obfs4")
        .push_setting("iat-mode", "1")
        .push_setting(
            "cert",
            "HP7WAMeNdUfIVbvWSptv9/0D6TWSQDy4BwII/4HUMnkBFUGvPK45gdyYPO6HweGJ8BW5S"
    );
    
    bridge2_builder.set_addrs(vec!["194.26.192.121:8443".parse()?]);
    bridge2_builder.set_ids(vec!["5B5DE0E426FFECDA128A0684B5A57EB827C9227".parse()?]);


    builder.bridges().bridges().push(bridge2_builder);


    let mut transport = TransportConfigBuilder::default();
    transport
        .protocols(vec!["obfs4".parse()?])
        .path(CfgPath::new("/usr/bin/obfs4proxy".into()))
        .run_on_startup(true);
    builder.bridges().transports().push(transport);

    let config = builder.build()?;

    Ok(())
}



//obfs4 185.117.73.71:31337 E315A7F8A5E2C1B4819D09D79C5A627D65C182AB cert=6A8hJlnBlk8wNW7PolPyT+i2RBsVLSrE8OS5ikV2d7tyHq0e3bO6coI6kAjRkJNtzZAmJA iat-mode=0
//obfs4 194.26.192.121:8443 5B5DE0E426FFECDA128A0684B5A57EB827C92270 cert=HP7WAMeNdUfIVbvWSptv9/0D6TWSQDy4BwII/4HUMnkBFUGvPK45gdyYPO6HweGJ8BW5SQ iat-mode=0
