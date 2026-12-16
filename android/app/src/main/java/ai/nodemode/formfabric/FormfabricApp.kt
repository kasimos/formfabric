package ai.nodemode.formfabric

import android.app.Application

class FormfabricApp : Application() {
    val engine: Engine by lazy { Engine(this) }
}
