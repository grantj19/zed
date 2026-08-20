use crate::{Editor, editor_settings::ContextMenuCommand};
use gpui::{App, WeakEntity, Window};
use project::TaskSourceKind;
use task::TaskTemplate;
use ui::ContextMenu;
use workspace::Workspace;

pub(crate) fn append_context_menu_commands(
    menu: ContextMenu,
    commands: &[ContextMenuCommand],
    workspace: WeakEntity<Workspace>,
    editor: WeakEntity<Editor>,
) -> ContextMenu {
    if commands.is_empty() {
        return menu;
    }

    let mut menu = menu.separator().header("Custom Commands");
    for (index, command) in commands.iter().enumerate() {
        let label = command.label.clone();
        let task_template = command.to_task_template();
        let workspace = workspace.clone();
        let editor = editor.clone();
        menu = menu.entry(label, None, move |window, cx| {
            schedule_context_menu_command(
                task_template.clone(),
                index,
                workspace.clone(),
                editor.clone(),
                window,
                cx,
            );
        });
    }
    menu
}

fn schedule_context_menu_command(
    task_template: TaskTemplate,
    command_index: usize,
    workspace: WeakEntity<Workspace>,
    editor: WeakEntity<Editor>,
    window: &mut Window,
    cx: &mut App,
) {
    editor
        .update(cx, |editor, cx| {
            let task_context = editor.task_context(window, cx);
            cx.spawn_in(window, async move |_, cx| {
                let Some(task_context) = task_context.await else {
                    return;
                };

                let task_source_kind = TaskSourceKind::AbsPath {
                    id_base: format!("context-menu-command-{command_index}").into(),
                    abs_path: task_context
                        .cwd
                        .clone()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned()
                        .into(),
                };

                let Some(resolved_task) =
                    task_template.resolve_task(&task_source_kind.to_id_base(), &task_context)
                else {
                    return;
                };

                workspace
                    .update_in(cx, |workspace, window, cx| {
                        workspace.schedule_resolved_task(
                            task_source_kind,
                            resolved_task,
                            false,
                            window,
                            cx,
                        );
                    })
                    .ok();
            })
            .detach();
        })
        .ok();
}

impl ContextMenuCommand {
    fn to_task_template(&self) -> TaskTemplate {
        TaskTemplate {
            label: self.label.clone(),
            command: self.command.clone(),
            args: self.args.clone(),
            env: self.env.clone(),
            cwd: self.cwd.clone(),
            use_new_terminal: self.use_new_terminal,
            ..TaskTemplate::default()
        }
    }
}
