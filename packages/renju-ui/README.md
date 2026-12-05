# @renju/ui

React共通SVG盤面`RenjuBoard`。描画と入力だけを担当します。

[props・入力仕様](../../docs/09-frontend-api.md)／[サンプル](../../examples/basic-viewer/src/main.tsx)。snapshotとgeometryはSDKから受け取り、逆変換済みの入力intentをアプリへ返します。通常着手、研究配置、注釈、閲覧専用を明示的に分けます。

自作コードはMITです。既存SVG／pointer方針の再利用と来歴は[Phase 3報告](../../docs/08-phase3.md)、[ライセンス監査](../../docs/LICENSE_AUDIT.md)を参照。

## 盤面画像

画像の生成と保存先は`@renju/ui/image`から利用します。`createBoardImage`／`renderBoardSvg`は既存RenjuBoardを再利用。`browserImageOutput`／`tauriImageOutput`のsaveとcopyを別操作で呼び出します。[使用例・制約](../../docs/13-portable-workspace-images.md)を参照。
