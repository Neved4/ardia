use crate::macros::string_enum;

string_enum!(AddressBar { Toolbar = "toolbar", Sidebar = "sidebar" } default Toolbar);
string_enum!(AddressBarButtons { Hover = "hover", Always = "always" } default Hover);
string_enum!(AddressBarAction { CopyLink = "copyLink", Bookmark = "bookmark", Share = "share", FindOnPage = "findOnPage" } default CopyLink);
string_enum!(TabAddressStyle { Separate = "separate", Compact = "compact" } default Separate);
