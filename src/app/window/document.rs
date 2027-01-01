//! Opening, saving and recovering the document of the window.

use std::cell::Cell;
use std::path::PathBuf;
use std::time::Duration;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{gio, glib};

use super::{ReefgraphApplicationWindow, log_dialog_error};
use crate::app::config::APP_ID;
use crate::app::recovery::{self, Snapshot};
use crate::diagrams;
use crate::shared::labels;
use crate::shared::markdown::{self, Embedding};

/// How long edits wait before the recovery snapshot is written.
const SNAPSHOT_DELAY: Duration = Duration::from_secs(2);

impl ReefgraphApplicationWindow {
    pub(super) fn load_text(&self, text: &str, file: Option<gio::File>) {
        let imp = self.imp();
        self.cancel_pending_parse();
        imp.syncing.set(true);
        imp.buffer.set_enable_undo(false);
        imp.buffer.set_text(text);
        imp.buffer.set_enable_undo(true);
        imp.buffer.place_cursor(&imp.buffer.start_iter());
        imp.syncing.set(false);

        match self.parse_source(text) {
            Some(diagram) => self.load_diagram(diagram),
            None => imp.flowchart_canvas.load_chart(Default::default()),
        }
        imp.file.replace(file);
        imp.embedding.replace(None);
        imp.etag.replace(None);
        imp.dirty.set(false);
        self.clear_recovery();
        self.update_title();
    }

    fn load_embedding(&self, embedding: Embedding, file: gio::File) {
        self.load_text(&embedding.source(), Some(file));
        self.imp().embedding.replace(Some(embedding));
    }

    pub async fn load_file(&self, file: &gio::File) {
        let (text, etag) = match file.load_contents_future().await {
            Ok((bytes, etag)) => (String::from_utf8(bytes.to_vec()).ok(), etag),
            Err(err) => {
                tracing::error!(error = %err, "failed to read diagram");
                (None, None)
            }
        };
        let Some(text) = text else {
            return self.toast(&gettext("Could not open the file"));
        };
        if is_markdown(file) {
            self.open_markdown(text, etag, file.clone()).await;
        } else {
            self.load_text(&text, Some(file.clone()));
            self.imp().etag.replace(etag);
        }
    }

    /// Opens a Mermaid block of a Markdown document, asking which one when
    /// there are several.
    async fn open_markdown(&self, text: String, etag: Option<glib::GString>, file: gio::File) {
        let mut blocks = markdown::mermaid_blocks(&text);
        let index = match blocks.len() {
            0 => return self.toast(&gettext("The file has no Mermaid diagrams")),
            1 => 0,
            _ => match self.choose_block(&text, &blocks).await {
                Some(index) => index,
                None => return,
            },
        };
        let block = blocks.swap_remove(index);
        self.load_embedding(Embedding::new(text, block), file);
        self.imp().etag.replace(etag);
    }

    async fn choose_block(&self, text: &str, blocks: &[markdown::MermaidBlock]) -> Option<usize> {
        let list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .build();
        for block in blocks {
            let source = block.source(text);
            let title = match diagrams::parse(&source) {
                Ok(diagram) => labels::diagram_kind(diagram.kind()),
                Err(_) => crate::shared::syntax::split_source(&source)
                    .map(|s| s.keyword().to_owned())
                    .unwrap_or_default(),
            };
            let row = adw::ActionRow::builder()
                .title(glib::markup_escape_text(&title))
                .subtitle(gettext("Line {}").replace("{}", &block.line.to_string()))
                .activatable(true)
                .build();
            row.add_suffix(&gtk::Image::from_icon_name("go-next-symbolic"));
            list.append(&row);
        }

        let dialog = adw::AlertDialog::new(
            Some(&gettext("Choose a Diagram")),
            Some(&gettext("The file has several Mermaid diagrams.")),
        );
        dialog.set_extra_child(Some(&list));
        dialog.add_response("cancel", &gettext("_Cancel"));
        dialog.set_close_response("cancel");

        let chosen = std::rc::Rc::new(Cell::new(None));
        list.connect_row_activated(glib::clone!(
            #[weak]
            dialog,
            #[strong]
            chosen,
            move |_, row| {
                chosen.set(usize::try_from(row.index()).ok());
                dialog.close();
            }
        ));
        dialog.choose_future(Some(self)).await;
        chosen.get()
    }

    pub(super) fn spawn_new_document(&self, source: &str) {
        let win = self.clone();
        let source = source.to_owned();
        glib::spawn_future_local(async move {
            if win.confirm_discard().await {
                win.load_text(&source, None);
            }
        });
    }

    pub(super) async fn open(&self) {
        if !self.confirm_discard().await {
            return;
        }
        let dialog = gtk::FileDialog::builder()
            .title(gettext("Open Diagram"))
            .modal(true)
            .filters(&file_filters())
            .build();
        match dialog.open_future(Some(self)).await {
            Ok(file) => self.load_file(&file).await,
            Err(err) => log_dialog_error(&err),
        }
    }

    /// Saves to the current file, asking for one first if needed. Returns
    /// whether the document was saved.
    pub(super) async fn save(&self) -> bool {
        let file = self.imp().file.borrow().clone();
        match file {
            Some(file) => self.write_file(&file).await,
            None => self.save_as().await,
        }
    }

    pub(super) async fn save_as(&self) -> bool {
        let initial_name = self
            .imp()
            .file
            .borrow()
            .as_ref()
            .and_then(|f| f.basename())
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| format!("{}.mmd", gettext("diagram")));
        let filters = file_filters();
        let dialog = gtk::FileDialog::builder()
            .title(gettext("Save Diagram"))
            .modal(true)
            .initial_name(initial_name)
            .filters(&filters)
            .build();
        if self.imp().embedding.borrow().is_some() {
            dialog.set_default_filter(filters.item(MARKDOWN_FILTER).and_downcast_ref());
        }
        match dialog.save_future(Some(self)).await {
            Ok(file) => self.write_file(&file).await,
            Err(err) => {
                log_dialog_error(&err);
                false
            }
        }
    }

    /// Writes the source, or, to a Markdown file, the Markdown document with
    /// the source in place of the block being edited. Saving to any other
    /// file writes the source alone and leaves the Markdown document behind.
    async fn write_file(&self, file: &gio::File) -> bool {
        let imp = self.imp();
        let source = self.source_text();
        let to_markdown = is_markdown(file);
        let contents = match imp.embedding.borrow_mut().as_mut() {
            Some(embedding) if to_markdown => embedding.replace(&source).to_owned(),
            _ => source,
        }
        .into_bytes();
        // Writing over the opened file fails if someone else changed it.
        let same_file = imp.file.borrow().as_ref().is_some_and(|f| f.equal(file));
        let etag = same_file.then(|| imp.etag.borrow().clone()).flatten();
        let mut result = replace_contents(file, contents, etag.as_deref()).await;
        if let Err((contents, err)) = result {
            result = if err.matches(gio::IOErrorEnum::WrongEtag) {
                if !self.confirm_overwrite().await {
                    return false;
                }
                replace_contents(file, contents, None).await
            } else {
                Err((contents, err))
            };
        }
        match result {
            Ok((_, etag)) => {
                if !to_markdown {
                    imp.embedding.replace(None);
                }
                imp.file.replace(Some(file.clone()));
                imp.etag.replace(etag);
                imp.dirty.set(false);
                self.clear_recovery();
                self.update_title();
                true
            }
            Err((_, err)) => {
                tracing::error!(error = %err, "failed to save diagram");
                self.toast(&gettext("Could not save the file"));
                false
            }
        }
    }

    async fn confirm_overwrite(&self) -> bool {
        let dialog = adw::AlertDialog::new(
            Some(&gettext("Overwrite Changed File?")),
            Some(&gettext(
                "The file changed on disk since it was opened. To keep both versions, cancel and use Save As.",
            )),
        );
        dialog.add_responses(&[
            ("cancel", &gettext("_Cancel")),
            ("overwrite", &gettext("_Overwrite")),
        ]);
        dialog.set_response_appearance("overwrite", adw::ResponseAppearance::Destructive);
        dialog.set_default_response(Some("cancel"));
        dialog.set_close_response("cancel");
        dialog.choose_future(Some(self)).await == "overwrite"
    }

    /// Asks what to do with unsaved changes. Returns whether the caller may
    /// discard the current document.
    pub(crate) async fn confirm_discard(&self) -> bool {
        if !self.imp().dirty.get() {
            return true;
        }
        let dialog = adw::AlertDialog::new(
            Some(&gettext("Save Changes?")),
            Some(&gettext(
                "The diagram has unsaved changes. Changes which are not saved will be permanently lost.",
            )),
        );
        dialog.add_responses(&[
            ("cancel", &gettext("_Cancel")),
            ("discard", &gettext("_Discard")),
            ("save", &gettext("_Save")),
        ]);
        dialog.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
        dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("save"));
        dialog.set_close_response("cancel");
        match dialog.choose_future(Some(self)).await.as_str() {
            "discard" => true,
            "save" => self.save().await,
            _ => false,
        }
    }

    /// Marks the document as unsaved and schedules a recovery snapshot.
    pub(super) fn mark_edited(&self) {
        self.set_dirty(true);
        let imp = self.imp();
        if imp.pending_snapshot.borrow().is_some() {
            return;
        }
        let id = glib::timeout_add_local_once(
            SNAPSHOT_DELAY,
            glib::clone!(
                #[weak(rename_to = win)]
                self,
                move || {
                    win.imp().pending_snapshot.take();
                    win.write_snapshot();
                }
            ),
        );
        imp.pending_snapshot.replace(Some(id));
    }

    fn write_snapshot(&self) {
        let imp = self.imp();
        let snapshot = Snapshot {
            uri: imp.file.borrow().as_ref().map(|f| f.uri().into()),
            line: imp.embedding.borrow().as_ref().map(Embedding::line),
            etag: imp.etag.borrow().as_ref().map(ToString::to_string),
            source: self.source_text(),
        };
        match recovery::write(&snapshot_path(), &snapshot) {
            Ok(()) => imp.has_snapshot.set(true),
            Err(err) => tracing::warn!(error = %err, "failed to write recovery snapshot"),
        }
    }

    /// Removes the snapshot written for the current document, if any.
    pub(super) fn clear_recovery(&self) {
        let imp = self.imp();
        if let Some(id) = imp.pending_snapshot.take() {
            id.remove();
        }
        if imp.has_snapshot.replace(false) {
            remove_snapshot();
        }
    }

    /// Offers to restore the document left unsaved by a session that did not
    /// end cleanly.
    pub(super) async fn offer_recovery(&self, snapshot: Snapshot) {
        let dialog = adw::AlertDialog::new(
            Some(&gettext("Restore Unsaved Diagram?")),
            Some(&gettext("Reefgraph closed before this diagram was saved.")),
        );
        dialog.add_responses(&[
            ("discard", &gettext("_Discard")),
            ("restore", &gettext("_Restore")),
        ]);
        dialog.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
        dialog.set_response_appearance("restore", adw::ResponseAppearance::Suggested);
        dialog.set_default_response(Some("restore"));
        // Dismissing the dialog must not lose the work.
        dialog.set_close_response("restore");
        match dialog.choose_future(Some(self)).await.as_str() {
            "discard" => remove_snapshot(),
            _ => self.restore(snapshot).await,
        }
    }

    async fn restore(&self, snapshot: Snapshot) {
        let mut file = snapshot.uri.as_deref().map(gio::File::for_uri);
        let mut embedding = None;
        if let Some(markdown_file) = file.as_ref().filter(|f| is_markdown(f)) {
            embedding = match markdown_file.load_contents_future().await {
                Ok((bytes, _)) => String::from_utf8(bytes.to_vec()).ok(),
                Err(_) => None,
            }
            .and_then(|text| {
                let block = markdown::mermaid_blocks(&text)
                    .into_iter()
                    .find(|block| Some(block.line) == snapshot.line)?;
                Some(Embedding::new(text, block))
            });
            // Without its block, saving would replace the whole document with
            // the diagram.
            if embedding.is_none() {
                file = None;
            }
        }
        self.load_text(&snapshot.source, file);
        let imp = self.imp();
        imp.embedding.replace(embedding);
        imp.etag.replace(snapshot.etag.map(Into::into));
        self.set_dirty(true);
        self.write_snapshot();
    }

    fn set_dirty(&self, dirty: bool) {
        if self.imp().dirty.replace(dirty) != dirty {
            self.update_title();
        }
    }

    fn update_title(&self) {
        let imp = self.imp();
        let file = imp.file.borrow();
        let name = file
            .as_ref()
            .and_then(|f| f.basename())
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| gettext("Untitled Diagram"));
        let title = if imp.dirty.get() {
            format!("• {name}")
        } else {
            name
        };
        let folder = file
            .as_ref()
            .and_then(|f| f.parent())
            .and_then(|p| p.path())
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        imp.window_title.set_title(&title);
        imp.window_title.set_subtitle(&folder);
        self.set_title(Some(&title));
    }
}

pub(super) fn snapshot_path() -> PathBuf {
    glib::user_data_dir().join(*APP_ID).join("recovery")
}

fn remove_snapshot() {
    if let Err(err) = recovery::remove(&snapshot_path()) {
        tracing::warn!(error = %err, "failed to remove recovery snapshot");
    }
}

fn is_markdown(file: &gio::File) -> bool {
    file.basename()
        .is_some_and(|name| markdown::is_markdown_name(&name.to_string_lossy()))
}

/// Writes `contents` if the file still has version `etag`, when one is given.
/// Returns the new version.
async fn replace_contents(
    file: &gio::File,
    contents: Vec<u8>,
    etag: Option<&str>,
) -> Result<(Vec<u8>, Option<glib::GString>), (Vec<u8>, glib::Error)> {
    file.replace_contents_future(
        contents,
        etag,
        false,
        gio::FileCreateFlags::REPLACE_DESTINATION,
    )
    .await
}

/// Position of the Markdown filter in `file_filters`.
const MARKDOWN_FILTER: u32 = 1;

fn file_filters() -> gio::ListStore {
    let mermaid = gtk::FileFilter::new();
    mermaid.set_name(Some(&gettext("Mermaid Diagrams")));
    mermaid.add_suffix("mmd");
    mermaid.add_suffix("mermaid");
    let markdown = gtk::FileFilter::new();
    markdown.set_name(Some(&gettext("Markdown Documents")));
    markdown.add_suffix("md");
    markdown.add_suffix("markdown");
    let all = gtk::FileFilter::new();
    all.set_name(Some(&gettext("All Files")));
    all.add_pattern("*");
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&mermaid);
    filters.append(&markdown);
    filters.append(&all);
    filters
}
