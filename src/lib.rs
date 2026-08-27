use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata,
    command::{Command, CommandError, CommandNode},
    command_wit::{Arg, Number},
    commands::CommandHandler,
    permission::{Permission, PermissionDefault, PermissionLevel},
    text::TextComponent,
};

struct FlyPlugin;
impl Plugin for FlyPlugin {
    fn new() -> Self {
        FlyPlugin
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "fly_command".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["QuantumSegfault".into(), "CuzImClicks".into()],
            description: "Adds the `/fly` command to control flight ability and speed.".into(),
            dependencies: vec![],
            permissions: vec![],
        }
    }

    fn on_load(&mut self, ctx: Context) -> pumpkin_plugin_api::Result<()> {
        let command = Command::new(
            &["fly".to_string()],
            "Grants or revokes the ability to fly. Also controls flight speed.",
        )
        .then(
            CommandNode::argument(
                "target",
                &pumpkin_plugin_api::command_wit::ArgumentType::Players,
            )
            .execute(NoSpeedExecutor)
            .then(
                CommandNode::argument(
                    "speed",
                    &pumpkin_plugin_api::command_wit::ArgumentType::Float((Some(0.0), Some(100.0))),
                )
                .execute(WithSpeedExecutor),
            ),
        )
        .execute(BaseExecutor);

        let perm = Permission {
            node: "fly_command:fly_command".into(),
            description: "Permission to run the `/fly` command".into(),
            default: PermissionDefault::Op(PermissionLevel::One),
            children: vec![],
        };

        ctx.register_permission(&perm)?;
        ctx.register_command(command, "fly_command:fly_command");

        Ok(())
    }

    fn on_unload(&mut self, _context: Context) -> pumpkin_plugin_api::Result<()> {
        Ok(())
    }
}

struct BaseExecutor;

impl CommandHandler for BaseExecutor {
    fn handle(
        &self,
        sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        _args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, pumpkin_plugin_api::command::CommandError> {
        let Some(player) = sender.as_player() else {
            let err_text = TextComponent::text("Failed to get ")
                .color_named(pumpkin_plugin_api::common::NamedColor::Red)
                .add_child(
                    TextComponent::text("`sender`")
                        .italic(true)
                        .color_named(pumpkin_plugin_api::common::NamedColor::Red),
                )
                .add_child(
                    TextComponent::text(" as player.")
                        .color_named(pumpkin_plugin_api::common::NamedColor::Red),
                );

            return Err(CommandError::CommandFailed(err_text));
        };

        let mut abilities = player.get_abilities();

        abilities.allow_flying = !abilities.allow_flying;

        if !abilities.allow_flying {
            abilities.flying = false;
        }

        player.set_abilities(abilities);

        Ok(1)
    }
}

struct NoSpeedExecutor;

impl CommandHandler for NoSpeedExecutor {
    fn handle(
        &self,
        _sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, pumpkin_plugin_api::command::CommandError> {
        let Arg::Players(targets) = args.get_value("target") else {
            return Err(CommandError::InvalidConsumption(Some("target".to_string())));
        };

        for player in targets {
            let mut abilities = player.get_abilities();

            abilities.allow_flying = !abilities.allow_flying;

            if !abilities.allow_flying {
                abilities.flying = false;
            }

            player.set_abilities(abilities);
        }

        Ok(1)
    }
}

struct WithSpeedExecutor;

impl CommandHandler for WithSpeedExecutor {
    fn handle(
        &self,
        _sender: pumpkin_plugin_api::command::CommandSender,
        _server: pumpkin_plugin_api::Server,
        args: pumpkin_plugin_api::command::ConsumedArgs,
    ) -> pumpkin_plugin_api::Result<i32, pumpkin_plugin_api::command::CommandError> {
        let Arg::Players(targets) = args.get_value("target") else {
            return Err(CommandError::InvalidConsumption(Some("target".to_string())));
        };

        let Arg::Num(Ok(speed)) = args.get_value("speed") else {
            return Err(CommandError::InvalidConsumption(Some("speed".to_string())));
        };

        for player in targets {
            let mut abilities = player.get_abilities();

            abilities.allow_flying = true;
            abilities.fly_speed = match speed {
                Number::Int32(s) => s as f32,
                Number::Int64(s) => s as f32,
                Number::Float32(s) => s,
                Number::Float64(s) => s as f32,
            };

            player.set_abilities(abilities);
        }

        Ok(1)
    }
}

pumpkin_plugin_api::register_plugin!(FlyPlugin);
