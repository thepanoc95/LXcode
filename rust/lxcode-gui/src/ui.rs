//! Xcode-style interface composition.

use iced::widget::{
    button, column, container, row, scrollable, text, text_editor, text_input, Column, Row, Space,
};
use iced::{Alignment, Background, Border, Color, Element, Fill};
use lxcode_core::build::Severity;
use lxcode_core::language::Language;
use lxcode_core::project::{Node, ProjectKind};
use lxcode_core::VERSION;

use crate::app::{self, App, ConsoleTab, Message, NavTab};
use crate::editor::LxHighlighter;
use crate::theme::{self, palette};

pub fn root(app: &App) -> Element<'_, Message> {
    let mut layout = column![toolbar(app)];
    if app.open_dialog {
        layout = layout.push(open_bar(app));
    }
    layout = layout.push(workspace(app));
    if app.show_console {
        layout = layout.push(console(app));
    }
    layout = layout.push(status_bar(app));
    container(layout)
        .width(Fill)
        .height(Fill)
        .style(theme::window)
        .into()
}

fn top_separator<'a>() -> Element<'a, Message> {
    container(Space::new().height(1))
        .width(Fill)
        .height(1)
        .style(theme::separator)
        .into()
}

fn vertical_separator<'a>(height: f32) -> Element<'a, Message> {
    container(Space::new().width(1))
        .width(1)
        .height(height)
        .style(theme::separator)
        .into()
}

fn language_badge(language: Language) -> Element<'static, Message> {
    let color = theme::from_hex(language.color_hex());
    container(
        text(language.badge())
            .size(9)
            .font(theme::ui_bold())
            .color(palette::TEXT_STRONG),
    )
    .width(16)
    .height(16)
    .align_x(Alignment::Center)
    .align_y(Alignment::Center)
    .style(move |_theme| container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 3.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn folder_glyph() -> Element<'static, Message> {
    container(Space::new().width(12))
        .width(12)
        .height(9)
        .style(|_theme| container::Style {
            background: Some(Background::Color(theme::rgb(0x54, 0x8B, 0xC8))),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 2.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn dot<'a>(color: Color) -> Element<'a, Message> {
    container(Space::new().width(7))
        .width(7)
        .height(7)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 4.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn chrome_button(label: &'static str, message: Message, active: bool) -> Element<'static, Message> {
    let style = if active {
        theme::chrome_button_active as fn(&iced::Theme, button::Status) -> button::Style
    } else {
        theme::chrome_button
    };
    button(text(label).size(11).font(theme::ui()))
        .padding([5, 9])
        .style(style)
        .on_press(message)
        .into()
}

// ---------------------------------------------------------------- toolbar ---

fn toolbar(app: &App) -> Element<'_, Message> {
    let build_label = if app.checking { "Building…" } else { "Build" };
    let build = button(
        row![
            text("▶")
                .size(8)
                .font(theme::ui())
                .color(palette::TEXT_STRONG),
            text(build_label)
                .size(11)
                .font(theme::ui_bold())
                .color(palette::TEXT_STRONG),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    )
    .padding([5, 11])
    .style(theme::build_button)
    .on_press(Message::Check);

    let stop = button(text("■").size(8).font(theme::ui()).color(palette::TERTIARY))
        .padding([5, 8])
        .style(theme::chrome_button);

    let scheme = container(
        row![
            column![
                text(app.target_name()).size(11).font(theme::ui()),
                text(app.target_kind()).size(9).color(palette::SECONDARY),
            ]
            .spacing(1),
            text("v").size(8).color(palette::TERTIARY),
        ]
        .spacing(9)
        .align_y(Alignment::Center),
    )
    .padding([3, 10])
    .style(theme::field_background);

    let mut right = row![].spacing(6).align_y(Alignment::Center);
    if app.checking {
        right = right.push(
            text("Checking active file…")
                .size(10)
                .color(palette::ACCENT),
        );
    }
    right = right.push(
        text(&app.status)
            .size(10)
            .color(palette::SECONDARY)
            .width(260),
    );
    right = right.push(chrome_button("Open", Message::OpenDialog, false));
    right = right.push(chrome_button("Save", Message::Save, false));
    right = right.push(chrome_button(
        "Inspector",
        Message::ToggleInspector,
        app.show_inspector,
    ));
    right = right.push(chrome_button(
        "Console",
        Message::ToggleConsole,
        app.show_console,
    ));

    let bar = row![
        chrome_button(
            if app.show_navigator {
                "Hide Nav"
            } else {
                "Show Nav"
            },
            Message::ToggleNavigator,
            app.show_navigator
        ),
        vertical_separator(22.0),
        build,
        stop,
        Space::new().width(8),
        scheme,
        Space::new().width(Fill),
        right,
    ]
    .spacing(7)
    .align_y(Alignment::Center);

    container(bar)
        .height(52)
        .width(Fill)
        .padding([0, 12])
        .align_y(Alignment::Center)
        .style(theme::toolbar)
        .into()
}

fn open_bar(app: &App) -> Element<'_, Message> {
    let mut content = column![].spacing(5);
    let input = text_input("/path/to/Project.xcodeproj", &app.dialog_path)
        .on_input(Message::DialogPathChanged)
        .on_submit(Message::DialogSubmit)
        .padding([5, 8])
        .size(11)
        .font(theme::ui())
        .style(theme::text_field)
        .width(480);

    let open = button(text("Open").size(11).font(theme::ui_bold()))
        .padding([5, 14])
        .style(theme::build_button)
        .on_press(Message::DialogSubmit);
    let cancel = button(text("Cancel").size(11).font(theme::ui()))
        .padding([5, 12])
        .style(theme::chrome_button)
        .on_press(Message::CloseDialog);

    content = content.push(
        row![
            text("Open project or folder")
                .size(11)
                .color(palette::SECONDARY),
            input,
            open,
            cancel,
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );
    if let Some(error) = &app.dialog_error {
        content = content.push(text(error).size(10).color(palette::RED));
    }
    container(content)
        .width(Fill)
        .padding([8, 12])
        .style(theme::chrome)
        .into()
}

// -------------------------------------------------------------- workspace ---

fn workspace(app: &App) -> Element<'_, Message> {
    let mut children: Vec<Element<'_, Message>> = Vec::new();
    if app.show_navigator {
        children.push(navigator(app));
    }
    children.push(editor_pane(app));
    if app.show_inspector {
        children.push(inspector(app));
    }
    row(children).width(Fill).height(Fill).into()
}

// -------------------------------------------------------------- navigator ---

fn navigator(app: &App) -> Element<'_, Message> {
    let tabs = row![
        nav_tab("Project", NavTab::Project, app),
        nav_tab("Find", NavTab::Find, app),
        nav_tab("Issues", NavTab::Issues, app),
    ]
    .spacing(3)
    .align_y(Alignment::Center);

    let header = container(tabs)
        .width(Fill)
        .padding([5, 7])
        .style(theme::header);

    let body: Element<'_, Message> = match app.nav_tab {
        NavTab::Project => column![search_field(app), filter_chips(app), tree(app)]
            .spacing(5)
            .height(Fill)
            .into(),
        NavTab::Find => find_results(app),
        NavTab::Issues => issue_list(app),
    };

    container(column![
        header,
        body,
        top_separator(),
        navigator_footer(app)
    ])
    .width(272)
    .height(Fill)
    .style(theme::sidebar)
    .into()
}

fn nav_tab(label: &'static str, tab: NavTab, app: &App) -> Element<'static, Message> {
    button(text(label).size(10.5).font(theme::ui()))
        .padding([4, 8])
        .style(theme::nav_tab(app.nav_tab == tab))
        .on_press(Message::SelectNavTab(tab))
        .into()
}

fn search_field(app: &App) -> Element<'_, Message> {
    container(
        text_input("Filter files", &app.search)
            .on_input(Message::SearchChanged)
            .padding([4, 7])
            .size(10.5)
            .font(theme::ui())
            .style(theme::text_field)
            .width(Fill),
    )
    .padding([6, 7])
    .width(Fill)
    .into()
}

fn filter_chips(app: &App) -> Element<'_, Message> {
    let mut chips = row![].spacing(3).padding([0, 7]);
    chips = chips.push(filter_chip("All", None, app));
    for language in Language::all_supported() {
        chips = chips.push(filter_chip(language.name(), Some(language), app));
    }
    chips.into()
}

fn filter_chip(
    label: &'static str,
    filter: Option<Language>,
    app: &App,
) -> Element<'static, Message> {
    button(text(label).size(9.5).font(theme::ui()))
        .padding([3, 6])
        .style(theme::nav_tab(app.filter == filter))
        .on_press(Message::ChangeFilter(filter))
        .into()
}

fn tree(app: &App) -> Element<'_, Message> {
    let Some(project) = &app.project else {
        return container(
            text("No project is open")
                .size(10.5)
                .color(palette::TERTIARY),
        )
        .padding(12)
        .into();
    };
    let mut rows: Vec<Element<'_, Message>> = Vec::new();
    tree_node(app, &project.tree, 0, &mut rows);
    if rows.is_empty() {
        rows.push(
            container(
                text("No files match the current filter")
                    .size(10.5)
                    .color(palette::TERTIARY),
            )
            .padding(12)
            .into(),
        );
    }
    scrollable(Column::with_children(rows).spacing(1))
        .height(Fill)
        .into()
}

fn tree_node<'a>(app: &'a App, node: &'a Node, depth: usize, rows: &mut Vec<Element<'a, Message>>) {
    if !node_visible(app, node) {
        return;
    }
    let key = app::node_key(node);
    let expanded = app.expanded.contains(&key);
    let selected = node.path.is_some() && app.active_path.as_deref() == node.path.as_deref();

    let mut content: Row<'a, Message> = row![].align_y(Alignment::Center).spacing(4);
    content = content.push(Space::new().width(4.0 + depth as f32 * 13.0));
    if node.is_group {
        content = content.push(
            text(if expanded { "v" } else { ">" })
                .size(8)
                .font(theme::mono())
                .color(palette::TERTIARY),
        );
        content = content.push(folder_glyph());
    } else {
        content = content.push(Space::new().width(5));
        content = content.push(language_badge(node.language));
    }

    let name_color = if node.missing {
        palette::RED
    } else {
        palette::TEXT
    };
    content = content.push(
        text(node.name.as_str())
            .size(11)
            .font(theme::ui())
            .color(name_color),
    );

    if let Some(path) = node.path.as_deref() {
        if let Some(code) = app.git_code(path) {
            content = content.push(Space::new().width(Fill));
            content = content.push(
                text(code.chars().next().unwrap_or(' ').to_string())
                    .size(9)
                    .font(theme::mono_bold())
                    .color(palette::ORANGE),
            );
        }
    }

    let row_button = button(content)
        .width(Fill)
        .padding([2, 3])
        .style(theme::tree_row(selected));

    if node.is_group {
        rows.push(
            row_button
                .on_press(Message::ToggleGroup(key.clone()))
                .into(),
        );
        if expanded {
            for child in &node.children {
                tree_node(app, child, depth + 1, rows);
            }
        }
    } else if let Some(path) = &node.path {
        if node.missing {
            rows.push(row_button.into());
        } else {
            rows.push(
                row_button
                    .on_press(Message::SelectFile(path.clone()))
                    .into(),
            );
        }
    } else {
        rows.push(row_button.into());
    }
}

fn node_visible(app: &App, node: &Node) -> bool {
    let search = app.search.trim().to_lowercase();
    let name_matches = search.is_empty() || node.name.to_lowercase().contains(&search);
    if node.is_group {
        let visible_child = node.children.iter().any(|child| node_visible(app, child));
        return visible_child || (name_matches && !node.children.is_empty());
    }
    let language_matches = app
        .filter
        .map(|language| node.language == language)
        .unwrap_or(true);
    name_matches && language_matches
}

fn navigator_footer(app: &App) -> Element<'_, Message> {
    let summary = match &app.project {
        Some(project) => {
            let counts = project
                .language_counts()
                .into_iter()
                .map(|(language, count)| format!("{} {count}", language.name()))
                .collect::<Vec<_>>()
                .join("  ·  ");
            format!("{} files   {counts}", project.tree.file_count())
        }
        None => "No project".to_owned(),
    };
    container(text(summary).size(9).color(palette::TERTIARY).width(Fill))
        .padding([5, 9])
        .width(Fill)
        .into()
}

fn find_results(app: &App) -> Element<'_, Message> {
    let Some(project) = &app.project else {
        return empty_nav("Open a project to search");
    };
    let query = app.search.trim().to_lowercase();
    if query.is_empty() {
        return empty_nav("Type a file name to search the project");
    }
    let mut rows: Vec<Element<'_, Message>> = Vec::new();
    for node in project.all_files().into_iter().take(200) {
        if !node.name.to_lowercase().contains(&query) {
            continue;
        }
        let Some(path) = &node.path else {
            continue;
        };
        let content = row![
            language_badge(node.language),
            column![
                text(node.name.as_str()).size(11).font(theme::ui()),
                text(app.relative_path(path))
                    .size(9)
                    .color(palette::TERTIARY),
            ]
            .spacing(1),
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        rows.push(
            button(content)
                .width(Fill)
                .padding([4, 6])
                .style(theme::tree_row(false))
                .on_press(Message::SelectFile(path.clone()))
                .into(),
        );
    }
    if rows.is_empty() {
        return empty_nav("No matching files");
    }
    container(column![
        container(
            text(format!("{query} — {} result(s)", rows.len()))
                .size(9)
                .color(palette::TERTIARY),
        )
        .padding([6, 8]),
        scrollable(Column::with_children(rows).spacing(1)).height(Fill),
    ])
    .height(Fill)
    .into()
}

fn issue_list(app: &App) -> Element<'_, Message> {
    let mut rows: Vec<Element<'_, Message>> = Vec::new();
    if let Some(outcome) = &app.outcome {
        for line in &outcome.lines {
            if !matches!(line.severity, Severity::Error | Severity::Warning) {
                continue;
            }
            rows.push(
                container(
                    text(line.text.as_str())
                        .size(10)
                        .font(theme::mono())
                        .color(theme::severity_color(line.severity))
                        .width(Fill),
                )
                .padding([3, 6])
                .width(Fill)
                .into(),
            );
        }
    }
    if rows.is_empty() {
        return empty_nav("No issues — build a file to check it");
    }
    let count = rows.len();
    container(column![
        container(
            text(format!("{count} issue(s)"))
                .size(9)
                .color(palette::TERTIARY),
        )
        .padding([6, 8]),
        scrollable(Column::with_children(rows).spacing(1)).height(Fill),
    ])
    .height(Fill)
    .into()
}

fn empty_nav(message: &'static str) -> Element<'static, Message> {
    container(
        text(message)
            .size(10.5)
            .color(palette::TERTIARY)
            .width(Fill),
    )
    .padding(14)
    .height(Fill)
    .into()
}

// ----------------------------------------------------------------- editor ---

fn editor_pane(app: &App) -> Element<'_, Message> {
    let mut pane = column![tab_strip(app), top_separator(), breadcrumb(app)];
    if app.active_file().is_some() {
        pane = pane.push(editor_body(app));
    } else {
        pane = pane.push(welcome(app));
    }
    container(pane)
        .width(Fill)
        .height(Fill)
        .style(theme::editor_pane)
        .into()
}

fn tab_strip(app: &App) -> Element<'_, Message> {
    let mut tabs = row![].spacing(1).align_y(Alignment::Center).padding([0, 4]);
    if app.tabs.is_empty() {
        tabs = tabs.push(
            container(text("No open editors").size(9.5).color(palette::TERTIARY)).padding([0, 6]),
        );
    }
    for (index, file) in app.tabs.iter().enumerate() {
        let active = index == app.active;
        let mut label: Row<'_, Message> = row![language_badge(file.language)].spacing(5);
        label = label.push(
            text(file.name())
                .size(10.5)
                .font(theme::ui())
                .color(if active {
                    palette::TEXT_STRONG
                } else {
                    palette::SECONDARY
                }),
        );
        if file.dirty {
            label = label.push(text("•").size(12).color(palette::ORANGE));
        }
        label = label.align_y(Alignment::Center);

        let select = button(label)
            .padding([4, 6])
            .style(theme::tab_style(active))
            .on_press(Message::SelectTab(index));
        let close = button(text("x").size(9).font(theme::mono()))
            .padding([3, 5])
            .style(theme::close_button)
            .on_press(Message::CloseTab(index));

        let tab_content = row![select, close].align_y(Alignment::Center);
        let shell = if active {
            container(tab_content).style(theme::tab_active)
        } else {
            container(tab_content).style(theme::tab_bar)
        };
        tabs = tabs.push(shell);
    }
    container(tabs)
        .height(32)
        .width(Fill)
        .style(theme::tab_bar)
        .into()
}

fn breadcrumb(app: &App) -> Element<'_, Message> {
    let (prefix, path) = match (app.active_file(), &app.project) {
        (Some(file), Some(project)) => (
            project.name.clone(),
            file.path
                .strip_prefix(&project.root)
                .unwrap_or(&file.path)
                .display()
                .to_string(),
        ),
        (Some(file), None) => (String::new(), file.path.display().to_string()),
        _ => match &app.project {
            Some(project) => (project.name.clone(), String::new()),
            None => (String::new(), String::new()),
        },
    };
    let mut crumbs = row![].spacing(5).align_y(Alignment::Center);
    if !prefix.is_empty() {
        crumbs = crumbs.push(text(prefix).size(10).color(palette::SECONDARY));
    }
    for segment in path.split('/') {
        if segment.is_empty() {
            continue;
        }
        crumbs = crumbs.push(text("›").size(9).color(palette::TERTIARY));
        crumbs = crumbs.push(text(segment.to_owned()).size(10).color(palette::SECONDARY));
    }
    if let Some(file) = app.active_file() {
        crumbs = crumbs.push(Space::new().width(Fill));
        crumbs = crumbs.push(
            text(format!(
                "{}  ·  {} lines",
                file.language.name(),
                file.content.line_count()
            ))
            .size(9)
            .color(palette::TERTIARY),
        );
    }
    container(crumbs)
        .height(27)
        .width(Fill)
        .padding([0, 12])
        .align_y(Alignment::Center)
        .style(theme::tab_bar)
        .into()
}

fn editor_body(app: &App) -> Element<'_, Message> {
    let Some(file) = app.active_file() else {
        return welcome(app);
    };
    text_editor(&file.content)
        .on_action(Message::EditorAction)
        .highlight_with::<LxHighlighter>(file.language, crate::editor::format)
        .font(theme::mono())
        .size(13)
        .line_height(1.55)
        .padding([10, 14])
        .style(theme::editor)
        .height(Fill)
        .into()
}

fn welcome(app: &App) -> Element<'_, Message> {
    let mut languages = row![].spacing(8);
    for language in Language::all_supported() {
        languages = languages.push(
            container(
                column![
                    language_badge(language),
                    text(language.name()).size(10).color(palette::SECONDARY),
                ]
                .spacing(6)
                .align_x(Alignment::Center),
            )
            .padding([9, 14])
            .style(theme::card),
        );
    }

    let open = button(text("Open Project…").size(11).font(theme::ui_bold()))
        .padding([6, 14])
        .style(theme::build_button)
        .on_press(Message::OpenDialog);

    let mut hints = column![
        text("LXcode")
            .size(34)
            .font(theme::ui_bold())
            .color(palette::TEXT_STRONG),
        text("Xcode-compatible development on Linux, built with Rust and iced")
            .size(12.5)
            .color(palette::SECONDARY),
        languages,
        open,
    ]
    .spacing(16)
    .align_x(Alignment::Center);

    if let Some(error) = &app.project_error {
        hints = hints.push(text(error).size(10.5).color(palette::RED));
    }
    hints = hints.push(
        text("Ctrl+O open  ·  Ctrl+S save  ·  Ctrl+B build")
            .size(9.5)
            .color(palette::TERTIARY),
    );

    container(hints)
        .width(Fill)
        .height(Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .padding(32)
        .into()
}

// -------------------------------------------------------------- inspector ---

fn inspector(app: &App) -> Element<'_, Message> {
    let header = container(
        row![
            text("File Inspector").size(10.5).font(theme::ui_bold()),
            Space::new().width(Fill),
            text("⌘⌥1").size(9).color(palette::TERTIARY),
        ]
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding([7, 9])
    .style(theme::header);

    let mut content = column![].spacing(14).padding([10, 11]);
    if let Some(file) = app.active_file() {
        content = content.push(
            row![
                language_badge(file.language),
                column![
                    text(file.name()).size(12).font(theme::ui_bold()),
                    text(file.language.kind_description())
                        .size(9.5)
                        .color(palette::TERTIARY),
                ]
                .spacing(1),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
        );

        content = content.push(inspector_section(
            "Identity",
            vec![
                info_row("Name", file.name()),
                info_row("Type", file.language.kind_description().to_owned()),
                info_row("Language", file.language.name().to_owned()),
                info_row("Size", lxcode_core::language::format_size(file.size)),
                info_row("Location", app.relative_path(&file.path)),
            ],
        ));

        content = content.push(inspector_section(
            "Target Membership",
            target_membership(app, &file.path),
        ));

        content = content.push(inspector_section(
            "Text Settings",
            vec![
                info_row("Encoding", "UTF-8".to_owned()),
                info_row("Line Endings", "LF".to_owned()),
                info_row("Indent", "4 spaces".to_owned()),
                info_row("Syntax", file.language.name().to_owned()),
            ],
        ));

        if let Some(tool) = app.toolchains.for_language(file.language) {
            content = content.push(inspector_section(
                "Toolchain",
                vec![
                    info_row("Compiler", tool.name.to_owned()),
                    info_row("Status", tool.summary()),
                ],
            ));
        }

        if let Some(outcome) = &app.outcome {
            content = content.push(inspector_section(
                "Last Build",
                vec![
                    info_row(
                        "Status",
                        if outcome.success {
                            "Succeeded".to_owned()
                        } else {
                            "Failed".to_owned()
                        },
                    ),
                    info_row(
                        "Issues",
                        format!(
                            "{} error(s), {} warning(s)",
                            outcome.error_count(),
                            outcome.warning_count()
                        ),
                    ),
                    info_row("Duration", format!("{} ms", outcome.duration_ms)),
                ],
            ));
        }
    } else if let Some(project) = &app.project {
        content = content.push(
            column![
                text(project.name.clone()).size(12).font(theme::ui_bold()),
                text(match project.kind {
                    ProjectKind::XcodeProject => "Xcode Project",
                    ProjectKind::Folder => "Folder",
                })
                .size(9.5)
                .color(palette::TERTIARY),
            ]
            .spacing(1),
        );
        content = content.push(inspector_section(
            "Project",
            vec![
                info_row("Name", project.name.clone()),
                info_row(
                    "Kind",
                    match project.kind {
                        ProjectKind::XcodeProject => "Xcode Project".to_owned(),
                        ProjectKind::Folder => "Folder".to_owned(),
                    },
                ),
                info_row("Files", project.tree.file_count().to_string()),
                info_row("Targets", project.targets.len().to_string()),
                info_row("Location", app.relative_path(&project.root)),
            ],
        ));
        for target in &project.targets {
            content = content.push(inspector_section(
                "Target",
                vec![
                    info_row("Name", target.name.clone()),
                    info_row("Type", target.kind.label().to_owned()),
                    info_row("Sources", target.sources.len().to_string()),
                ],
            ));
        }
    }

    let mut tool_rows: Vec<Element<'_, Message>> = Vec::new();
    for tool in app.toolchains.all() {
        tool_rows.push(
            row![
                dot(if tool.available() {
                    palette::GREEN_BRIGHT
                } else {
                    palette::DISABLED
                }),
                text(tool.name).size(10).color(palette::TEXT),
                Space::new().width(Fill),
                text(if tool.available() { "Ready" } else { "Missing" })
                    .size(9)
                    .color(if tool.available() {
                        palette::SECONDARY
                    } else {
                        palette::TERTIARY
                    }),
            ]
            .spacing(6)
            .align_y(Alignment::Center)
            .into(),
        );
    }
    content = content.push(inspector_section("Toolchains", tool_rows));

    container(column![
        header,
        top_separator(),
        scrollable(content).height(Fill)
    ])
    .width(288)
    .height(Fill)
    .style(theme::inspector)
    .into()
}

fn inspector_section<'a>(
    title: &'static str,
    rows: Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    column![
        text(title)
            .size(9)
            .font(theme::ui_bold())
            .color(palette::TERTIARY),
        Column::with_children(rows).spacing(6),
    ]
    .spacing(7)
    .into()
}

fn info_row(label: &'static str, value: String) -> Element<'static, Message> {
    row![
        text(label).size(10).color(palette::SECONDARY).width(72),
        text(value).size(10).color(palette::TEXT).width(Fill),
    ]
    .spacing(4)
    .into()
}

fn target_membership<'a>(app: &'a App, path: &'a std::path::Path) -> Vec<Element<'a, Message>> {
    let Some(project) = &app.project else {
        return vec![text("No targets").size(10).color(palette::TERTIARY).into()];
    };
    if project.targets.is_empty() {
        return vec![text("This folder has no native targets")
            .size(10)
            .color(palette::TERTIARY)
            .into()];
    }
    project
        .targets
        .iter()
        .map(|target| {
            let member = target.sources.iter().any(|source| source == path);
            row![
                membership_box(member),
                column![
                    text(target.name.clone()).size(10).color(palette::TEXT),
                    text(target.kind.label()).size(9).color(palette::TERTIARY),
                ]
                .spacing(1),
            ]
            .spacing(6)
            .align_y(Alignment::Center)
            .into()
        })
        .collect()
}

fn membership_box(member: bool) -> Element<'static, Message> {
    container(Space::new().width(9))
        .width(11)
        .height(11)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(if member {
                palette::ACCENT
            } else {
                palette::FIELD
            })),
            border: Border {
                color: if member {
                    palette::ACCENT
                } else {
                    palette::BORDER
                },
                width: 1.0,
                radius: 2.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

// ---------------------------------------------------------------- console ---

fn console(app: &App) -> Element<'_, Message> {
    let mut tabs = row![].spacing(3).align_y(Alignment::Center);
    for (tab, label) in [
        (ConsoleTab::Build, "Build".to_owned()),
        (
            ConsoleTab::Problems,
            format!(
                "Problems  {}{}",
                app.error_count(),
                if app.warning_count() > 0 {
                    format!("  {}", app.warning_count())
                } else {
                    String::new()
                }
            ),
        ),
        (ConsoleTab::Debug, "Debug".to_owned()),
    ] {
        let active = app.console_tab == tab;
        let color = if tab == ConsoleTab::Problems && app.error_count() > 0 {
            palette::RED
        } else {
            palette::SECONDARY
        };
        tabs = tabs.push(
            button(text(label).size(10).font(theme::ui()).color(color))
                .padding([4, 8])
                .style(theme::console_tab(active))
                .on_press(Message::SelectConsoleTab(tab)),
        );
    }

    let header = container(
        row![
            tabs,
            Space::new().width(Fill),
            if app.checking {
                Element::from(text("Building…").size(9.5).color(palette::ACCENT))
            } else {
                Element::from(Space::new().height(0))
            },
            button(text("Clear").size(9.5).font(theme::ui()))
                .padding([3, 8])
                .style(theme::chrome_button)
                .on_press(Message::ClearConsole),
            chrome_button("Build", Message::Check, false,),
        ]
        .spacing(7)
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding([3, 8])
    .style(theme::header);

    let body: Element<'_, Message> = match app.console_tab {
        ConsoleTab::Build | ConsoleTab::Problems => console_output(app),
        ConsoleTab::Debug => container(
            text("Debug adapter output will appear here when a DAP session is connected.")
                .size(10)
                .color(palette::TERTIARY),
        )
        .padding(12)
        .height(Fill)
        .into(),
    };

    container(column![top_separator(), header, body])
        .width(Fill)
        .height(176)
        .style(theme::console)
        .into()
}

fn console_output(app: &App) -> Element<'_, Message> {
    if app.console.is_empty() {
        return container(
            text("No build output yet — press Build or Ctrl+B.")
                .size(10)
                .font(theme::mono())
                .color(palette::TERTIARY),
        )
        .padding(12)
        .height(Fill)
        .into();
    }
    let mut lines: Vec<Element<'_, Message>> = Vec::new();
    for line in &app.console {
        if matches!(app.console_tab, ConsoleTab::Problems)
            && !matches!(line.severity, Severity::Error | Severity::Warning)
        {
            continue;
        }
        if line.text.is_empty() {
            lines.push(Space::new().height(6).into());
        } else {
            lines.push(
                text(line.text.as_str())
                    .size(10.5)
                    .font(theme::mono())
                    .color(theme::severity_color(line.severity))
                    .width(Fill)
                    .into(),
            );
        }
    }
    if lines.is_empty() {
        lines.push(
            text("No problems were reported.")
                .size(10)
                .color(palette::TERTIARY)
                .into(),
        );
    }
    scrollable(column(lines).spacing(1).padding([6, 10]))
        .height(Fill)
        .into()
}

// ------------------------------------------------------------- status bar ---

fn status_bar(app: &App) -> Element<'_, Message> {
    let branch = app
        .git
        .as_ref()
        .map(|status| status.branch.clone())
        .unwrap_or_else(|| "no repository".to_owned());
    let changes = app
        .git
        .as_ref()
        .map(|status| status.changes.len())
        .unwrap_or(0);
    let language = app
        .active_file()
        .map(|file| file.language.name().to_owned())
        .unwrap_or_else(|| "—".to_owned());

    container(
        row![
            dot(if app.git.is_some() {
                palette::GREEN_BRIGHT
            } else {
                palette::DISABLED
            }),
            text(branch)
                .size(9.5)
                .font(theme::mono())
                .color(palette::SECONDARY),
            text(format!("{changes} changes"))
                .size(9.5)
                .color(palette::TERTIARY),
            Space::new().width(14),
            text(&app.status)
                .size(9.5)
                .color(palette::SECONDARY)
                .width(Fill),
            text(language).size(9.5).color(palette::SECONDARY),
            Space::new().width(10),
            text("UTF-8").size(9.5).color(palette::TERTIARY),
            Space::new().width(8),
            text("LF").size(9.5).color(palette::TERTIARY),
            Space::new().width(10),
            text(format!("{} toolchains", app.toolchains.available_count()))
                .size(9.5)
                .color(palette::TERTIARY),
            Space::new().width(10),
            text(format!("LXcode {VERSION}"))
                .size(9.5)
                .color(palette::TERTIARY),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .height(25)
    .width(Fill)
    .padding([0, 10])
    .style(theme::status_bar)
    .into()
}
