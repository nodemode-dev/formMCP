package ai.nodemode.formmcp

import android.app.Application

class FormmcpApp : Application() {
    val engine: Engine by lazy { Engine(this) }
    val files: Files by lazy { Files(this) }
}
