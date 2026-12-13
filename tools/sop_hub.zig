// SPDX-License-Identifier: MPL-2.0
// This window can only return to the shell or request First Shift (exit 42).
const std = @import("std");
const c = @cImport({
    @cInclude("gossamer.h");
    @cInclude("gtk/gtk.h");
    @cInclude("webkit2/webkit2.h");
});
const page = @embedFile("st-gabriels.html");
const marker = std.mem.indexOf(u8, page, "<title>").?;
const hub = page[0..marker] ++ "<meta name=\"sop-host\" content=\"local\">" ++ page[marker..];

const Request = struct {
    handle: c.GossamerHandle,
    play: bool = false,
    loaded: bool = false,
};

fn decide(_: *c.WebKitWebView, choice: *c.WebKitPolicyDecision, kind: c.WebKitPolicyDecisionType, data: c.gpointer) callconv(.c) c.gboolean {
    if (kind == c.WEBKIT_POLICY_DECISION_TYPE_RESPONSE) return 0;
    const req: *Request = @ptrCast(@alignCast(data orelse return 0));
    if (kind == c.WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION) {
        const action = c.webkit_navigation_policy_decision_get_navigation_action(@ptrCast(choice));
        const uri = c.webkit_uri_request_get_uri(c.webkit_navigation_action_get_request(action));
        if (uri != null and std.mem.eql(u8, std.mem.span(uri), "about:blank")) {
            c.webkit_policy_decision_use(choice);
            return 1;
        }
        if (req.loaded and uri != null and std.mem.eql(u8, std.mem.span(uri), "sop:first-shift") and c.webkit_navigation_action_is_user_gesture(action) != 0) {
            c.webkit_policy_decision_ignore(choice);
            req.play = c.gossamer_request_close(req.handle) == c.GOSSAMER_OK;
            return 1;
        }
    }
    c.webkit_policy_decision_ignore(choice);
    return 1;
}
fn loaded(_: *c.WebKitWebView, event: c.WebKitLoadEvent, data: c.gpointer) callconv(.c) void {
    const req: *Request = @ptrCast(@alignCast(data orelse return));
    if (event == c.WEBKIT_LOAD_FINISHED) req.loaded = true;
}
fn deny(_: *c.WebKitWebView, permission: *c.WebKitPermissionRequest, _: c.gpointer) callconv(.c) c.gboolean {
    c.webkit_permission_request_deny(permission);
    return 1;
}
pub fn main() !u8 {
    const handle = c.gossamer_create_ex("SOP · St Gabriel’s", 1120, 740, 640, 520, 0, 0, 1, 1, 0, 0);
    if (handle == 0) return error.CannotCreateGossamer;
    var consumed = false;
    defer if (!consumed) c.gossamer_destroy(handle);
    const widget = c.gossamer_frame_gtk_widget(handle) orelse return error.MissingGtkWindow;
    if (c.g_type_check_instance_is_a(@ptrCast(@alignCast(widget)), c.gtk_window_get_type()) == 0)
        return error.UnexpectedGtkWindow;
    if (c.gossamer_registry_add(handle) == 0) return error.CannotRegisterWindow;
    const web = c.gtk_bin_get_child(@ptrCast(@alignCast(widget))) orelse return error.MissingWebView;
    if (c.g_type_check_instance_is_a(@ptrCast(web), c.webkit_web_view_get_type()) == 0)
        return error.UnexpectedWebView;
    var request = Request{ .handle = handle };
    if (c.g_signal_connect_data(web, "decide-policy", @ptrCast(&decide), &request, null, 0) == 0)
        return error.Policy;
    if (c.g_signal_connect_data(web, "permission-request", @ptrCast(&deny), null, null, 0) == 0)
        return error.PermissionPolicy;
    if (c.g_signal_connect_data(web, "load-changed", @ptrCast(&loaded), &request, null, 0) == 0)
        return error.Load;
    if (c.gossamer_load_html(handle, hub) != c.GOSSAMER_OK) return error.Html;
    if (c.gossamer_show(handle) != c.GOSSAMER_OK) return error.Show;
    c.gossamer_run(handle);
    consumed = true;
    return if (request.play) 42 else 0;
}
