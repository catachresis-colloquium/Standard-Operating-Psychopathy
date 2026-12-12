// SPDX-License-Identifier: MPL-2.0
// Linux-only bridge for the opt-in live kitchen; no Gossamer IPC bridge.
const std = @import("std");
const c = @cImport({
    @cInclude("gossamer.h");
    @cInclude("gtk/gtk.h");
    @cInclude("webkit2/webkit2.h");
    @cInclude("glib-unix.h");
    @cInclude("signal.h");
    @cInclude("stdio.h");
});

const Policy = struct {
    handle: c.GossamerHandle,
    url: [:0]const u8,
    root: []const u8,
    loaded: bool = false,
    failed: bool = false,
};

fn validate(url: []const u8) ?[]const u8 {
    const prefix = "http://127.0.0.1:";
    if (!std.mem.startsWith(u8, url, prefix)) return null;
    const split = std.mem.indexOf(u8, url[prefix.len..], "/#") orelse return null;
    const delim = prefix.len + split;
    const port_text = url[prefix.len..delim];
    if (port_text.len == 0 or !std.ascii.isDigit(port_text[0])) return null;
    for (port_text) |byte| if (!std.ascii.isDigit(byte)) return null;
    const port = std.fmt.parseUnsigned(u16, port_text, 10) catch return null;
    if (port == 0) return null;
    const capability = url[delim + 2 ..];
    if (capability.len != 48) return null;
    for (capability) |byte| {
        if (!std.ascii.isDigit(byte) and !(byte >= 'a' and byte <= 'f')) return null;
    }
    return url[0 .. delim + 1];
}

fn decide(_: *c.WebKitWebView, choice: *c.WebKitPolicyDecision, kind: c.WebKitPolicyDecisionType, data: c.gpointer) callconv(.c) c.gboolean {
    const policy: *Policy = @ptrCast(@alignCast(data orelse return 1));
    if (kind == c.WEBKIT_POLICY_DECISION_TYPE_RESPONSE) return 0;
    if (kind == c.WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION and !policy.loaded) {
        const action = c.webkit_navigation_policy_decision_get_navigation_action(@ptrCast(choice));
        const uri = c.webkit_uri_request_get_uri(c.webkit_navigation_action_get_request(action));
        if (uri != null) {
            const candidate = std.mem.span(uri);
            if (std.mem.eql(u8, candidate, policy.url) or std.mem.eql(u8, candidate, policy.root)) {
                policy.loaded = true;
                c.webkit_policy_decision_use(choice);
                return 1;
            }
        }
    }
    c.webkit_policy_decision_ignore(choice);
    return 1;
}

fn denyPermission(_: *c.WebKitWebView, permission: *c.WebKitPermissionRequest, _: c.gpointer) callconv(.c) c.gboolean {
    c.webkit_permission_request_deny(permission);
    return 1;
}

fn stop(data: c.gpointer) callconv(.c) c.gboolean {
    const policy: *Policy = @ptrCast(@alignCast(data orelse return 0));
    _ = c.gossamer_request_close(policy.handle);
    return 1;
}

fn loadFailed(_: *c.WebKitWebView, _: c.WebKitLoadEvent, _: [*c]const u8, _: *c.GError, data: c.gpointer) callconv(.c) c.gboolean {
    const policy: *Policy = @ptrCast(@alignCast(data orelse return 1));
    policy.failed = true;
    _ = c.gossamer_request_close(policy.handle);
    return 1;
}

// The pinned GTK shell exposes a native chooser but no per-window mode mask.
// Keep its two live forms. Remove other choice handlers before show/refresh.
fn kitchenChooser(window: *c.GtkWindow, handle: c.GossamerHandle) !*c.GtkWidget {
    const header = c.gtk_window_get_titlebar(window) orelse return error.MissingHeader;
    const children = c.gtk_container_get_children(@ptrCast(header));
    defer c.g_list_free(children);
    var chooser: ?*c.GtkWidget = null;
    var child = children;
    while (child != null) : (child = child.*.next) {
        const widget: *c.GtkWidget = @ptrCast(@alignCast(child.*.data));
        if (c.g_type_check_instance_is_a(@ptrCast(widget), c.gtk_menu_button_get_type()) != 0) {
            if (chooser != null) return error.UnexpectedHeader;
            chooser = widget;
        }
    }
    const menu = chooser orelse return error.MissingChooser;
    const popover = c.gtk_menu_button_get_popover(@ptrCast(menu)) orelse return error.MissingChooser;
    const box = c.gtk_bin_get_child(@ptrCast(popover)) orelse return error.MissingChoices;
    if (c.g_type_check_instance_is_a(@ptrCast(box), c.gtk_box_get_type()) == 0) return error.UnexpectedChooser;
    const items = c.gtk_container_get_children(@ptrCast(box));
    defer c.g_list_free(items);
    var text_count: usize = 0;
    var gui_count: usize = 0;
    var item = items;
    while (item != null) : (item = item.*.next) {
        const widget: *c.GtkWidget = @ptrCast(@alignCast(item.*.data));
        if (c.g_type_check_instance_is_a(@ptrCast(widget), c.gtk_label_get_type()) != 0) continue;
        if (c.g_type_check_instance_is_a(@ptrCast(widget), c.gtk_model_button_get_type()) == 0) return error.UnexpectedChoice;
        var label: [*c]u8 = null;
        c.g_object_get(widget, "text", &label, @as(?[*:0]const u8, null));
        if (label == null) return error.UnnamedChoice;
        defer c.g_free(label);
        if (std.mem.eql(u8, std.mem.span(label), "Text (TUI)")) {
            text_count += 1;
        } else if (std.mem.eql(u8, std.mem.span(label), "Graphical (GUI)")) {
            gui_count += 1;
        } else {
            if (c.g_signal_handlers_disconnect_matched(widget, c.G_SIGNAL_MATCH_DATA, 0, 0, null, null, @ptrFromInt(handle)) != 1)
                return error.UnexpectedChoiceHandler;
            c.gtk_widget_set_no_show_all(widget, 1);
            c.gtk_widget_hide(widget);
        }
    }
    if (text_count != 1 or gui_count != 1) return error.MissingChoices;
    c.gtk_widget_set_sensitive(menu, 0);
    return menu;
}

fn loadChanged(_: *c.WebKitWebView, event: c.WebKitLoadEvent, data: c.gpointer) callconv(.c) void {
    if (event == c.WEBKIT_LOAD_FINISHED) c.gtk_widget_set_sensitive(@ptrCast(@alignCast(data)), 1);
}

pub fn main() !void {
    var line: [100]u8 = undefined;
    if (c.fgets(&line, line.len, c.stdin) == null) return error.MissingPrivateEndpoint;
    const input = std.mem.sliceTo(&line, 0);
    if (input.len == 0 or input[input.len - 1] != '\n') return error.InvalidPrivateEndpoint;
    line[input.len - 1] = 0;
    const url = line[0 .. input.len - 1 :0];
    const root = validate(url) orelse return error.InvalidPrivateEndpoint;

    const handle = c.gossamer_create_ex("SOP · Live Kitchen", 780, 680, 0, 0, 0, 0, 1, 1, 0, 0);
    if (handle == 0) return error.CannotCreateGossamer;
    var consumed = false;
    defer if (!consumed) c.gossamer_destroy(handle);
    // Public borrowed toplevel. The single WebKit child is verified at this pin.
    const widget = c.gossamer_frame_gtk_widget(handle) orelse return error.MissingGtkWindow;
    if (c.g_type_check_instance_is_a(@ptrCast(@alignCast(widget)), c.gtk_window_get_type()) == 0)
        return error.UnexpectedGtkWindow;
    const chooser = try kitchenChooser(@ptrCast(@alignCast(widget)), handle);
    // Gossamer cleanup removes this one registry entry on every destroy/run exit.
    if (c.gossamer_registry_add(handle) == 0) return error.CannotRegisterWindow;
    const web = c.gtk_bin_get_child(@ptrCast(@alignCast(widget))) orelse return error.MissingWebView;
    if (c.g_type_check_instance_is_a(@ptrCast(web), c.webkit_web_view_get_type()) == 0)
        return error.UnexpectedWebView;

    var policy = Policy{ .handle = handle, .url = url, .root = root };
    if (c.g_signal_connect_data(web, "decide-policy", @ptrCast(&decide), &policy, null, 0) == 0)
        return error.CannotSetNavigationPolicy;
    if (c.g_signal_connect_data(web, "permission-request", @ptrCast(&denyPermission), null, null, 0) == 0)
        return error.CannotSetPermissionPolicy;
    if (c.g_signal_connect_data(web, "load-failed", @ptrCast(&loadFailed), &policy, null, 0) == 0)
        return error.CannotWatchLoad;
    if (c.g_signal_connect_data(web, "load-changed", @ptrCast(&loadChanged), chooser, null, 0) == 0)
        return error.CannotWatchLoad;
    const term_watch = c.g_unix_signal_add(c.SIGTERM, &stop, &policy);
    if (term_watch == 0) return error.CannotWatchTermination;
    defer _ = c.g_source_remove(term_watch);

    if (c.gossamer_navigate(handle, url.ptr) != c.GOSSAMER_OK) return error.CannotNavigate;
    if (c.gossamer_show(handle) != c.GOSSAMER_OK) return error.CannotShow;
    c.gossamer_run(handle); // Consumes the handle.
    consumed = true;
    if (policy.failed) return error.KitchenLoadFailed;
}
