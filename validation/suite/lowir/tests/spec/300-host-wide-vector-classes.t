declare function @callee(%a : obj<32x32> [classes=sse256]) -> obj<64x64> [result_classes=sse512]

function @wrapper(%a : obj<32x32> [classes=sse256], %fp : ptr) -> obj<64x64> [result_classes=sse512] {
  block ^entry:
    %r = call obj<64x64> @callee(%a)
    %s = call obj<64x64> %fp(%a) as (%arg : obj<32x32> [classes=sse256]) -> obj<64x64> [result_classes=sse512]
    return obj<64x64> %s
}
