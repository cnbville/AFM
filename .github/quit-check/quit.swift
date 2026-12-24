// quit <pid> dock|logout|restart: what the Dock and loginwindow send.
import AppKit
let pid = pid_t(CommandLine.arguments[1])!, how = CommandLine.arguments[2]
if how == "dock" {
  print("terminate:", NSRunningApplication(processIdentifier: pid)?.terminate() ?? false)
} else {
  func code(_ s: String) -> UInt32 { s.utf8.reduce(0) { $0 << 8 | UInt32($1) } }
  let e = NSAppleEventDescriptor(eventClass: code("aevt"), eventID: code("quit"), targetDescriptor: NSAppleEventDescriptor(processIdentifier: pid), returnID: -1, transactionID: 0)
  e.setAttribute(NSAppleEventDescriptor(enumCode: code(how == "logout" ? "logo" : "rrst")), forKeyword: code("why?"))
  do {
    let r = try e.sendEvent(options: [.waitForReply], timeout: 60)
    print("reply:", r)
  } catch { print("error:", error) }
}
