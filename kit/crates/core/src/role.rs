//! Accessibility roles. The names are ARIA's, which developers know; a backend maps each onto
//! its platform's accessibility role.

use serde::{Deserialize, Deserializer};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Button,
    Checkbox,
    Switch,
    List,
    ListItem,
    Heading,
    Link,
    Tab,
    TabList,
    TabPanel,
    TextBox,
    Status,
    Dialog,
    /// A window's frame (ours draws its own, D62).
    Window,
    Toolbar,
    Region,
    Main,
    Navigation,
    Alert,
    Separator,
    Image,
    Radio,
    Option,
    ListBox,
    RadioGroup,
    Slider,
    /// How much of a task is done; its range holds the share, and has none while that is unknown.
    ProgressBar,
    Menu,
    MenuItem,
    Tooltip,
    /// A hierarchical list (a sidebar, an outline) and its items, which may expand.
    Tree,
    TreeItem,
    /// A table: rows of cells under column headers.
    Grid,
    Row,
    ColumnHeader,
    Cell,
    /// Not exposed to assistive technology.
    None,
    /// A generic container; also what an unknown role becomes.
    Group,
}

impl Role {
    pub fn parse(s: &str) -> Role {
        match s {
            "button" => Role::Button,
            "checkbox" => Role::Checkbox,
            "switch" => Role::Switch,
            "list" => Role::List,
            "listitem" => Role::ListItem,
            "heading" => Role::Heading,
            "link" => Role::Link,
            "tab" => Role::Tab,
            "tablist" => Role::TabList,
            "tabpanel" => Role::TabPanel,
            "textbox" => Role::TextBox,
            "status" => Role::Status,
            "dialog" => Role::Dialog,
            "window" => Role::Window,
            "toolbar" => Role::Toolbar,
            "region" => Role::Region,
            "main" => Role::Main,
            "navigation" => Role::Navigation,
            "alert" => Role::Alert,
            "separator" => Role::Separator,
            "img" | "image" => Role::Image,
            "radio" => Role::Radio,
            "option" => Role::Option,
            "listbox" => Role::ListBox,
            "radiogroup" => Role::RadioGroup,
            "slider" => Role::Slider,
            "progressbar" => Role::ProgressBar,
            "menu" => Role::Menu,
            "menuitem" => Role::MenuItem,
            "tooltip" => Role::Tooltip,
            "tree" => Role::Tree,
            "treeitem" => Role::TreeItem,
            "grid" | "table" | "treegrid" => Role::Grid,
            "row" => Role::Row,
            "columnheader" => Role::ColumnHeader,
            "gridcell" | "cell" => Role::Cell,
            "none" => Role::None,
            _ => Role::Group,
        }
    }

    /// The ARIA name.
    pub fn name(self) -> &'static str {
        match self {
            Role::Button => "button",
            Role::Checkbox => "checkbox",
            Role::Switch => "switch",
            Role::List => "list",
            Role::ListItem => "listitem",
            Role::Heading => "heading",
            Role::Link => "link",
            Role::Tab => "tab",
            Role::TabList => "tablist",
            Role::TabPanel => "tabpanel",
            Role::TextBox => "textbox",
            Role::Status => "status",
            Role::Dialog => "dialog",
            Role::Window => "window",
            Role::Toolbar => "toolbar",
            Role::Region => "region",
            Role::Main => "main",
            Role::Navigation => "navigation",
            Role::Alert => "alert",
            Role::Separator => "separator",
            Role::Image => "image",
            Role::Radio => "radio",
            Role::Option => "option",
            Role::ListBox => "listbox",
            Role::RadioGroup => "radiogroup",
            Role::Slider => "slider",
            Role::ProgressBar => "progressbar",
            Role::Menu => "menu",
            Role::MenuItem => "menuitem",
            Role::Tooltip => "tooltip",
            Role::Tree => "tree",
            Role::TreeItem => "treeitem",
            Role::Grid => "grid",
            Role::Row => "row",
            Role::ColumnHeader => "columnheader",
            Role::Cell => "gridcell",
            Role::None => "none",
            Role::Group => "group",
        }
    }
}

impl<'de> Deserialize<'de> for Role {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Ok(Role::parse(&s))
    }
}
